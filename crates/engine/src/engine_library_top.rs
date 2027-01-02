//! CR401 visibility operations, continuous reveals, and historical top-card knowledge.
use super::*;
use crate::cards::{CastFilter, LibrarySelectionFilter, StaticAbilityFragment};

pub use rustmage_actions::LibraryTopCastPermission;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum RevealedLibraryRemainder {
    Graveyard(SharedVec<ObjectRef>),
    BottomRandom {
        owner: Player,
        cards: SharedVec<ObjectRef>,
    },
}

impl RevealedLibraryRemainder {
    pub(super) fn cards(&self) -> &[ObjectRef] {
        match self {
            Self::Graveyard(cards) | Self::BottomRandom { cards, .. } => cards.as_slice(),
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn reveals_library_top(fragment: &StaticAbilityFragment) -> bool {
    matches!(fragment, StaticAbilityFragment::RevealLibraryTop)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) trait LibraryTopCost: Sized {
    fn counter_cost(self) -> Option<u16>;
}
impl LibraryTopCost for LibraryTopCastPermission {
    fn counter_cost(self) -> Option<u16> {
        self.definition
            .static_ability_groups()
            .get(usize::from(self.ability))?
            .fragments
            .iter()
            .any(|fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::CastFromLibraryTopByRemovingCreatureCounter
                )
            })
            .then_some(1)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LibraryTopCastUse {
    pub player: Player,
    pub permission: LibraryTopCastPermission,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LibraryRevealEvent {
    pub sequence: u64,
    pub source: ObjectRef,
    pub player: Player,
    pub revealed: RevealedLibraryCard,
    /// Historical result, not an assertion about the card's current zone.
    pub drawn: Option<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct VisibilityOperation {
    pub starting_top: [Option<ObjectRef>; 2],
    pub changed: [bool; 2],
    pub land: bool,
    pub defer_public_top: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
type PrivateKnownTop = [Option<(ObjectRef, u8)>; 2];

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TopManaOffer {
    player: Player,
    object: ObjectRef,
    amount: u32,
    revealed: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct LibraryTopState {
    pub operation: Option<VisibilityOperation>,
    pub reveal: Option<LibraryRevealEvent>,
    reveal_reference_viewers: u8,
    /// Private exact current-top knowledge, indexed by library owner.
    pub private_known_top: Option<Box<PrivateKnownTop>>,
    mana_offer: Option<TopManaOffer>,
    pub cast_uses: legality_work::Rows<LibraryTopCastUse>,
    continuous_sources: legality_work::Rows<CardId>,
    continuously_revealed: [Option<ObjectRef>; 2],
    continuous_interrupted: [bool; 2],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl LibraryTopState {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + std::mem::size_of_val(self.cast_uses.as_slice())
            + std::mem::size_of_val(self.continuous_sources.as_slice())
            + self
                .private_known_top
                .as_deref()
                .map_or(0, std::mem::size_of_val)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn visit_limited_library_top_casts(
        &self,
        actor: Player,
        proposed: Option<&Action>,
        sorcery: bool,
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let requested = match Self::priority_origin(proposed) {
            Some(PaidCastOrigin::LibraryTop { permission }) => Some(permission),
            Some(_) => return false,
            None => None,
        };
        if self.state.static_sources.is_empty()
            && self
                .state
                .copy_recipes
                .as_ref()
                .is_none_or(|rows| rows.is_empty())
        {
            return false;
        }
        let Some(card) = self.top_library_card(actor) else {
            return false;
        };
        if proposed.is_some_and(|a| Self::priority_card(a) != Some(card)) {
            return false;
        }
        let top = &self.state.objects[card as usize];
        if top.zone != Zone::Library || top.owner != actor {
            return false;
        }
        let mut evaluation = None;
        let copied = self
            .state
            .copy_recipes
            .as_ref()
            .into_iter()
            .flat_map(|rows| rows.iter().map(|row| row.object.card));
        // Providers are unique below. Only compare a permission with
        // uses of that physical card, retaining its exact copy origin.
        let by_source = self
            .state
            .library_top
            .as_ref()
            .filter(|state| !state.cast_uses.is_empty())
            .map(|state| {
                legality_work::charge(self.state.objects.len());
                let mut index = legality_work::table(Vec::new(), self.state.objects.len());
                for used in legality_work::rows(&state.cast_uses) {
                    if used.player == actor {
                        index[used.permission.source.card as usize].push(used.permission);
                    }
                }
                index
            });
        let mut visited = legality_work::table(false, self.state.objects.len());
        for id in self.state.static_sources.iter().copied().chain(copied) {
            if requested.is_some_and(|p| p.source != self.object_ref(id))
                || std::mem::replace(&mut visited[id as usize], true)
            {
                continue;
            }
            let provider = &self.state.objects[id as usize];
            if provider.zone != Zone::Battlefield
                || provider.controller != actor
                || self.is_face_down(self.object_ref(id))
            {
                continue;
            }
            let source = self.object_ref(id);
            let source_definition = self.copiable_recipe(source).definition;
            let copied_definition = source_definition != provider.card;
            if copied_definition && !self.printed_abilities_available(id) {
                continue;
            }
            for (ability, group) in source_definition.static_ability_groups().iter().enumerate() {
                if !group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::CastInstantSorceryFromLibraryTopOnceEachTurn
                            | StaticAbilityFragment::CastFromLibraryTopSharingLinkedTypeOnceEachTurn
                            | StaticAbilityFragment::CastFromLibraryTopOnceEachOwnTurn(_)
                            | StaticAbilityFragment::CastFromLibraryTopByRemovingCreatureCounter
                            | StaticAbilityFragment::CastCreaturePowerAtMostFromLibraryTopOnceEachTurn(_)
                    )
                }) || !entry_modes::group_enabled(self, source, group)
                {
                    continue;
                }
                let permission = LibraryTopCastPermission {
                    source,
                    definition: source_definition,
                    ability: u16::try_from(ability).capacity("static ability index"),
                    copy_origin: self.copy_ability_origin(source),
                };
                if requested.is_some_and(|p| p != permission)
                    || by_source.as_ref().is_some_and(|index| {
                        legality_work::rows(&index[id as usize]).contains(&permission)
                    })
                    || (!copied_definition
                        && evaluation
                            .get_or_insert_with(|| self.evaluated_abilities())
                            .as_ref()
                            .is_some_and(|evaluation| !evaluation.group_available(source, ability)))
                {
                    continue;
                }
                let physical = top.card;
                let faces = || {
                    CastFace::paid_choices(physical)
                        .filter_map(|face| {
                            let definition = face.definition(physical)?;
                            (!definition.is_land()
                                && !matches!(definition.effect(), Effect::Unsupported))
                            .then_some((face, definition, None))
                        })
                        .chain(
                            manifest::FaceDownCause::CAST_METHODS
                                .into_iter()
                                .filter_map(|method| {
                                    self.face_down_cast_definition(card, method)
                                        .map(|definition| {
                                            (CastFace::Normal, definition, Some(method))
                                        })
                                }),
                        )
                };
                for (face, definition, face_down) in faces() {
                    if !group.fragments.iter().any(|fragment| match *fragment {
                        StaticAbilityFragment::CastFromLibraryTopByRemovingCreatureCounter => true,
                        StaticAbilityFragment::CastFromLibraryTopSharingLinkedTypeOnceEachTurn => {
                            let kinds = self.spell_face_kinds_for(actor, self.object_ref(card), definition);
                            kinds & self.linked_exile_card_types(self, source, permission.copy_origin, None) != 0
                        }
                        StaticAbilityFragment::CastInstantSorceryFromLibraryTopOnceEachTurn => {
                            CastFilter::InstantSorcery.matches(definition)
                        }
                        StaticAbilityFragment::CastFromLibraryTopOnceEachOwnTurn(filter) => {
                            actor == self.state.active && self.proposed_spell_matches(actor, self.object_ref(card), definition, filter)
                        }
                        StaticAbilityFragment::CastCreaturePowerAtMostFromLibraryTopOnceEachTurn(
                            maximum,
                        ) => {
                            definition.is_creature()
                                && self.proposed_creature_stats(actor, card, definition).power <= maximum
                        }
                        _ => false,
                    }) {
                        continue;
                    }
                    let methods: &[CastMethod] = if let Some(method) = face_down.as_ref() {
                        std::slice::from_ref(method)
                    } else {
                        &[
                            CastMethod::Normal,
                            CastMethod::Free,
                            CastMethod::Blitz,
                            CastMethod::Sneak,
                            CastMethod::Cleave,
                            CastMethod::Overload,
                        ]
                    };
                    let blitz = (face == CastFace::Normal)
                        .then(|| definition.blitz_spec())
                        .flatten();
                    for &method in methods {
                        let method_available = match method {
                            CastMethod::Normal => !definition.info().mana_cost.is_empty(),
                            CastMethod::Disguise | CastMethod::Morph => true,
                            CastMethod::Free => {
                                self.turn_or_filtered_free_cast_available(actor, card, definition)
                            }
                            CastMethod::Blitz => blitz.is_some(),
                            CastMethod::Sneak => {
                                face == CastFace::Normal && self.sneak_window(actor, card)
                            }
                            CastMethod::Cleave => definition.cleave().is_some(),
                            CastMethod::Overload => definition.overload().is_some(),
                            _ => unreachable!("library-top casting method"),
                        };
                        if !method_available {
                            continue;
                        }
                        for flash_surcharge in [false, true] {
                            if method == CastMethod::Sneak && flash_surcharge {
                                continue;
                            }
                            if self.permitted_cast_with_alternative(
                                actor,
                                card,
                                method,
                                face,
                                sorcery,
                                flash_surcharge,
                                None,
                                None,
                                None,
                                false,
                                cast_permissions::OriginAlternative {
                                    library_top: Some(permission),
                                    ..Default::default()
                                },
                            ) && emit(Action::AnnounceLibraryTop {
                                object: self.object_ref(card),
                                face,
                                method,
                                flash_surcharge,
                                permission,
                            }) {
                                return true;
                            }
                        }
                    }
                    if face_down.is_none()
                        && self.visit_paid_cast_alternative_face(
                            actor,
                            card,
                            face,
                            sorcery,
                            PaidCastOrigin::LibraryTop { permission },
                            cast_alternatives,
                            emit,
                        )
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub(super) fn use_library_top_cast_permission(
        &mut self,
        player: Player,
        permission: LibraryTopCastPermission,
    ) {
        if permission.counter_cost().is_none() {
            self.state
                .library_top
                .get_or_insert_default()
                .cast_uses
                .push(LibraryTopCastUse { player, permission });
        }
    }

    pub(super) fn attached_library_top_permission(&self, player: Player) -> bool {
        let provides = |fragment: &StaticAbilityFragment| {
            matches!(fragment, StaticAbilityFragment::AttachmentLookAtLibraryTop)
        };
        let mut evaluation = None;
        self.state.attachment_sources.iter().copied().any(|id| {
            let provider = &self.state.objects[id as usize];
            if provider.zone != Zone::Battlefield || !provider.card.static_fragments().any(provides)
            {
                return false;
            }
            let Some(bearer) = self.attachment_recipient(id) else {
                return false;
            };
            if self.state.objects[bearer.card as usize].controller != player {
                return false;
            }
            let source = self.object_ref(id);
            evaluation
                .get_or_insert_with(|| self.evaluated_abilities())
                .as_ref()
                .map_or_else(
                    || self.continuous_fragment_available(id, provides),
                    |evaluation| {
                        evaluation.result.objects[bearer.card as usize]
                            .grants
                            .iter()
                            .any(|grant| {
                                grant.source == source
                                    && grant.kind
                                        == ability_order::GrantedAbilityKind::LookAtLibraryTop
                            })
                    },
                )
        })
    }

    pub(super) fn register_continuous_library_reveal(&mut self, source: CardId) {
        let sources = &mut self
            .state
            .library_top
            .get_or_insert_default()
            .continuous_sources;
        if !sources.contains(&source) {
            sources.push(source);
        }
    }

    pub(super) fn continuously_revealed_library_top(&self, player: Player) -> Option<ObjectRef> {
        let state = self.state.library_top.as_ref()?;
        if state.continuous_sources.is_empty() || self.continuous_library_top_deferred(player) {
            return None;
        }
        state
            .continuous_sources
            .iter()
            .any(|&id| {
                let object = &self.state.objects[id as usize];
                object.controller == player && self.active_rule_fragment(id, reveals_library_top)
            })
            .then(|| self.top_library_card(player).map(|id| self.object_ref(id)))
            .flatten()
    }

    pub(super) fn departed_continuous_library_reveal_source(&mut self, source: CardId) {
        if self
            .state
            .library_top
            .as_ref()
            .is_some_and(|state| state.continuous_sources.contains(&source))
        {
            // A later return of the same physical permanent is a separate event.
            // Account for the interval without this provider before it can return.
            self.refresh_continuously_revealed_library_tops();
        }
    }

    fn refresh_continuously_revealed_library_tops(&mut self) {
        let Some(state) = self.state.library_top.as_ref() else {
            return;
        };
        if state.continuous_sources.is_empty() && state.continuously_revealed == [None; 2] {
            return;
        }
        let prior = state.continuously_revealed;
        let interrupted = state.continuous_interrupted;
        let players = [Player::P0, Player::P1];
        let mut revealed = players.map(|player| self.continuously_revealed_library_top(player));
        for player in players {
            let index = player.index();
            let Some(prior) = prior[index] else {
                continue;
            };
            if (revealed[index] != Some(prior) || interrupted[index])
                && self.object_ref(prior.card) == prior
                && self.state.objects[prior.card as usize].zone == Zone::Library
            {
                // CR401.6. The physical card stays in this library, but its
                // next appearance is a new object. A zone departure already
                // supplies this change, so leave normal move receipts alone.
                self.state.objects[prior.card as usize].generation = prior
                    .generation
                    .checked_add(1)
                    .capacity("revealed top object generation exhausted");
                let next = self.object_ref(prior.card);
                if revealed[index] == Some(prior) {
                    revealed[index] = Some(next);
                }
                if !interrupted[index] && self.top_library_card(player) == Some(prior.card) {
                    // The reveal stopped, but the same card remains publicly known.
                    self.remember_library_top(player, next);
                } else if let Some(data) = &mut self.state.explore_data
                    && data.known_top[index] == Some(prior)
                {
                    data.known_top[index] = None;
                }
                if let Some(tops) = self
                    .state
                    .library_top
                    .as_mut()
                    .and_then(|state| state.private_known_top.as_mut())
                    && tops[index].is_some_and(|(object, _)| object == prior)
                {
                    tops[index] = None;
                }
            }
        }
        let state = self
            .state
            .library_top
            .as_mut()
            .or_rollback("continuous reveal state");
        state.continuously_revealed = revealed;
        state.continuous_interrupted = [false; 2];
        if state
            .private_known_top
            .as_ref()
            .is_some_and(|tops| tops.iter().all(Option::is_none))
        {
            state.private_known_top = None;
        }
        state.continuous_sources.retain(|&id| {
            let object = &self.state.objects[id as usize];
            // A phased permanent is inactive but returns in the same incarnation.
            matches!(object.zone, Zone::Battlefield | Zone::PhasedOut)
                && object.card.static_fragments().any(reveals_library_top)
        });
    }

    pub(super) fn prepare_library_visibility(&mut self, action: &Action) {
        if self
            .state
            .library_top
            .as_ref()
            .is_some_and(|s| s.operation.is_some())
        {
            return;
        }
        self.refresh_continuously_revealed_library_tops();
        if !self
            .state
            .library_top
            .as_ref()
            .is_some_and(|s| !s.continuous_sources.is_empty())
            && !self.state.players.iter().any(|p| {
                p.library_top_life_play || p.library_top_play || p.opposing_library_top_play
            })
            && !self.state.objects.iter().any(|o| {
                o.card.static_fragments().any(|f| {
                    matches!(
                        f,
                        StaticAbilityFragment::LookAtLibraryTop
                            | StaticAbilityFragment::LookAtLibraryTopIf(_)
                            | StaticAbilityFragment::AttachmentLookAtLibraryTop
                    )
                })
            })
            && !self.state.copy_recipes.as_ref().is_some_and(|rows| {
                rows.iter().any(|row| {
                    row.recipe.definition.static_fragments().any(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::LookAtLibraryTop
                                | StaticAbilityFragment::LookAtLibraryTopIf(_)
                        )
                    })
                })
            })
        {
            return;
        }
        let starting_top = [Player::P0, Player::P1]
            .map(|player| self.top_library_card(player).map(|id| self.object_ref(id)));
        let land = matches!(
            action,
            Action::PlayLand { .. }
                | Action::PlayLandBack { .. }
                | Action::PlayPermittedLandBack { .. }
                | Action::PlayTaxedExileLand { .. }
                | Action::PlayGraveyardPermanent {
                    permanent_type: PermanentType::Land,
                    ..
                }
                | Action::PlaySourceGraveyardLand { .. }
                | Action::PlaySelectedOutsideLand
                | Action::PlayGrantedGraveyardLand { .. }
                | Action::PlayResolutionLandBack { .. }
                | Action::PlayExileAllowanceLand { .. }
                | Action::PlayCollectedExileLand { .. }
                | Action::PlayLinkedFreeLand { .. }
                | Action::PlayLinkedPaidLand { .. }
        );
        let defer_public_top = land
            || (matches!(self.state.pending, Pending::Priority) && !matches!(action, Action::Pass))
            || matches!(
                action,
                Action::CastExiledDuringResolution { .. }
                    | Action::CastRevealedDuringResolution { .. }
                    | Action::CastFreeDuringResolution { .. }
            );
        self.state.library_top.get_or_insert_default().operation = Some(VisibilityOperation {
            starting_top,
            changed: [false; 2],
            land,
            defer_public_top,
        });
    }

    pub(super) fn continuous_library_top_deferred(&self, player: Player) -> bool {
        self.library_top_deferred(player)
            && (self.state.library_top.as_ref().is_some_and(|state| {
                state
                    .operation
                    .as_ref()
                    .is_some_and(|operation| operation.defer_public_top)
            }) || self.state.announcing.as_ref().is_some_and(|a| !a.trigger)
                || self.state.mana_announcement_stack.is_some()
                || self.plot_payment().is_some())
    }

    pub(super) fn finish_library_visibility(&mut self) {
        let ongoing = self.state.announcing.as_ref().is_some_and(|a| !a.trigger)
            || self.state.mana_announcement_stack.is_some()
            || self.plot_payment().is_some()
            || (self.state.entry_batch.is_some()
                && self
                    .state
                    .library_top
                    .as_ref()
                    .and_then(|s| s.operation.as_ref())
                    .is_some_and(|o| o.land));
        if !ongoing && let Some(state) = &mut self.state.library_top {
            state.operation = None;
        }
        self.refresh_continuously_revealed_library_tops();
        if !ongoing
            && self.state.library_top.as_ref().is_some_and(|s| {
                s.reveal.is_none()
                    && s.private_known_top.is_none()
                    && s.cast_uses.is_empty()
                    && s.continuous_sources.is_empty()
            })
        {
            self.state.library_top = None;
        }
    }
    pub(super) fn may_see_library_top_reference(&self, viewer: Player, owner: Player) -> bool {
        self.shares_information(viewer, owner)
            || (self.shares_information(viewer, owner.other())
                && self.state.players[owner.other().index()].opposing_library_top_play)
    }

    // Historical reveal records must not gain a new exact-object witness later.
    pub(super) fn reveal_library_reference_viewers(&self, owner: Player) -> u8 {
        [Player::P0, Player::P1]
            .into_iter()
            .filter(|&viewer| self.may_see_library_top_reference(viewer, owner))
            .fold(0, |mask, viewer| mask | (1 << viewer.index()))
    }

    pub(super) fn observe_last_library_reveal(&self, viewer: Player) -> Option<LibraryRevealEvent> {
        let state = self.state.library_top.as_ref()?;
        let mut event = state.reveal.clone()?;
        if state.reveal_reference_viewers & (1 << viewer.index()) == 0 {
            event.revealed.object = RevealedLibraryCard::FACE_ONLY;
        }
        Some(event)
    }

    pub(super) fn observe_library_top(
        &self,
        viewer: Player,
        owner: Player,
    ) -> Option<RevealedLibraryCard> {
        let top = self.visible_library_top(viewer, owner)?;
        Some(RevealedLibraryCard {
            object: if self.may_see_library_top_reference(viewer, owner) {
                top
            } else {
                RevealedLibraryCard::FACE_ONLY
            },
            card: self.state.objects[top.card as usize].card,
        })
    }

    pub(super) fn remember_private_library_top(
        &mut self,
        owner: Player,
        viewer: Player,
        object: ObjectRef,
    ) {
        // Remember who witnessed this look, even after control of a turn changes.
        let mask = (1 << viewer.index()) | (1 << self.decision_controller(viewer).index());
        self.remember_library_top_witnesses(owner, object, mask);
    }
    pub(super) fn remember_library_top_witnesses(
        &mut self,
        owner: Player,
        object: ObjectRef,
        mask: u8,
    ) {
        assert_eq!(self.top_library_card(owner), Some(object.card));
        assert_eq!(self.object_ref(object.card), object);
        let tops = self
            .state
            .library_top
            .get_or_insert_default()
            .private_known_top
            .get_or_insert_with(|| Box::new([None; 2]));
        if let Some((prior, viewers)) = &mut tops[owner.index()]
            && *prior == object
        {
            *viewers |= mask;
        } else {
            tops[owner.index()] = Some((object, mask));
        }
    }
    pub(super) fn private_library_top(&self, viewer: Player, owner: Player) -> Option<ObjectRef> {
        let (object, mask) = self
            .state
            .library_top
            .as_ref()?
            .private_known_top
            .as_ref()?[owner.index()]?;
        (mask & (1 << viewer.index()) != 0
            && self.top_library_card(owner) == Some(object.card)
            && self.object_ref(object.card) == object
            && self.state.objects[object.card as usize].zone == Zone::Library)
            .then_some(object)
    }
    pub(super) fn library_top_changed(&mut self, player: Player) {
        if let Some(state) = &mut self.state.library_top
            && state.continuously_revealed[player.index()].is_some()
        {
            state.continuous_interrupted[player.index()] = true;
        }
        self.forget_private_library_top(player);
        if let Some(o) = self
            .state
            .library_top
            .as_mut()
            .and_then(|s| s.operation.as_mut())
        {
            o.changed[player.index()] = true;
        }
    }
    pub(super) fn forget_private_library_top(&mut self, player: Player) {
        if let Some(state) = &mut self.state.library_top
            && let Some(tops) = &mut state.private_known_top
        {
            tops[player.index()] = None;
            if tops.iter().all(Option::is_none) {
                state.private_known_top = None;
            }
        }
    }
    pub(super) fn library_top_deferred(&self, player: Player) -> bool {
        self.state
            .library_top
            .as_ref()
            .and_then(|s| s.operation.as_ref())
            .is_some_and(|o| {
                o.changed[player.index()]
                    || o.starting_top[player.index()]
                        != self.top_library_card(player).map(|id| self.object_ref(id))
            })
    }
    fn reveal_top_for(&mut self, item: &SpellView) -> Option<LibraryRevealEvent> {
        self.reveal_top_for_source(item.controller, item.source.map(|source| source.object))
    }

    fn reveal_top_for_source(
        &mut self,
        player: Player,
        source: Option<ObjectRef>,
    ) -> Option<LibraryRevealEvent> {
        let id = self.top_library_card(player)?;
        let revealed = RevealedLibraryCard {
            object: self.object_ref(id),
            card: self.state.objects[id as usize].card,
        };
        let reference_viewers = self.reveal_library_reference_viewers(player);
        self.remember_library_top(player, revealed.object);
        self.state
            .library_top
            .get_or_insert_default()
            .reveal_reference_viewers = reference_viewers;
        let sequence = self
            .state
            .library_top
            .as_ref()
            .and_then(|s| s.reveal.as_ref())
            .map_or(0, |e| e.sequence)
            .checked_add(1)
            .capacity("library reveal sequence exhausted");
        Some(LibraryRevealEvent {
            sequence,
            source: source?,
            player,
            revealed,
            drawn: None,
        })
    }

    pub(super) fn start_top_mana_offer(
        &mut self,
        player: Player,
        minimum_colored_symbols: u16,
        amount: u32,
    ) -> bool {
        let Some(card) = self.top_library_card(player) else {
            return false;
        };
        let object = self.object_ref(card);
        self.remember_private_library_top(player, player, object);
        let offer = TopManaOffer {
            player,
            object,
            amount,
            revealed: false,
        };
        if self.state.objects[card as usize]
            .card
            .colored_mana_symbol_count()
            < usize::from(minimum_colored_symbols)
        {
            self.put_top_mana_offer_in_hand(offer);
            return false;
        }
        self.state
            .library_top
            .as_mut()
            .or_rollback("library top")
            .mana_offer = Some(offer);
        let skip_to = self.state.active_resolution().pc;
        self.state.pending = Pending::EffectOptional { player, skip_to };
        true
    }

    pub(super) fn complete_top_mana_offer(&mut self, accept: bool) -> bool {
        let Some(mut offer) = self
            .state
            .library_top
            .as_mut()
            .and_then(|state| state.mana_offer.take())
        else {
            return false;
        };
        if accept && self.top_mana_offer_current(offer) {
            let source = self
                .state
                .resolving
                .as_ref()
                .or_rollback("active resolution")
                .item
                .source
                .or_rollback("library effect requires source")
                .object;
            let reveal = self.reveal_top_for_source(offer.player, Some(source));
            self.state
                .library_top
                .as_mut()
                .or_rollback("library top")
                .reveal = reveal;
            offer.revealed = true;
            let mask = ability_world::CharacteristicWorld::colors(self, offer.object.card) & 31;
            if mask != 0 && offer.amount != 0 {
                let production = ManaProduction::Combination {
                    mask,
                    amount: u64::from(offer.amount),
                };
                let item = &self.state.active_resolution().item;
                let quality = self.item_mana_quality(item, production.quality());
                self.state
                    .library_top
                    .as_mut()
                    .or_rollback("library top")
                    .mana_offer = Some(offer);
                self.offer_effect_mana(
                    offer.player,
                    production,
                    [offer.player == Player::P0, offer.player == Player::P1],
                    quality,
                );
                return true;
            }
        }
        self.put_top_mana_offer_in_hand(offer);
        self.run_program();
        true
    }

    pub(super) fn finish_top_mana_offer(&mut self) {
        if let Some(offer) = self
            .state
            .library_top
            .as_mut()
            .and_then(|state| state.mana_offer.take())
        {
            self.put_top_mana_offer_in_hand(offer);
        }
    }

    fn top_mana_offer_current(&self, offer: TopManaOffer) -> bool {
        self.top_library_card(offer.player) == Some(offer.object.card)
            && self.object_ref(offer.object.card) == offer.object
    }

    fn put_top_mana_offer_in_hand(&mut self, offer: TopManaOffer) {
        if self.top_mana_offer_current(offer) {
            let mut movement = self.entry_move(offer.object.card, Zone::Hand, false);
            movement.reveal_hand = offer.revealed;
            movement.public_origin = offer.revealed;
            self.stage_entries(vec![movement], None);
        }
    }

    fn move_revealed_top_to_hand(&mut self, id: CardId) {
        let event = self.move_object(id, Zone::Hand);
        if event.moved && event.destination == Zone::Hand {
            self.remember_public_hand(event.after);
        }
    }

    pub(super) fn replace_remembered_destructions_from_libraries(&mut self, kinds: u16) {
        let counts = self
            .state
            .active_resolution_mut()
            .facts
            .as_mut()
            .map_or([0; 2], |facts| {
                std::mem::take(&mut facts.remembered_controller_counts)
            });
        let mut moves = Vec::new();
        for player in [self.state.active, self.state.active.other()] {
            for _ in 0..counts[player.index()] {
                let mut revealed = Vec::new();
                let mut matching = None;
                for &id in self.state.players[player.index()].library.iter().rev() {
                    legality_work::charge(1);
                    let object = &self.state.objects[id as usize];
                    if !object.is_card() {
                        continue;
                    }
                    revealed.push(object.card);
                    if self.current_kinds(id) & kinds != 0 {
                        matching = Some(id);
                        break;
                    }
                }
                for card in revealed {
                    self.record_zone_reveal(card, player, Zone::Library);
                }
                if let Some(id) = matching {
                    let event = self.move_object(id, Zone::Exile);
                    if event.moved && event.destination == Zone::Exile {
                        let mut movement =
                            self.entry_move(event.after.card, Zone::Battlefield, false);
                        movement.controller = player;
                        movement.public_origin = true;
                        moves.push(movement);
                    }
                }
            }
        }
        self.stage_entries_then_shuffle_libraries(moves, counts.map(|count| count != 0));
    }

    pub(super) fn reveal_top_for_nonland_permanents(&mut self) {
        let mut nonlands = [0u128; 2];
        for (id, object) in self.state.objects.iter().enumerate() {
            if object.zone == Zone::Battlefield && self.current_kinds(id as CardId) & 2 == 0 {
                nonlands[object.controller.index()] += 1;
            }
        }
        let mut revealed = Vec::new();
        let mut moves = Vec::new();
        for player in [self.state.active, self.state.active.other()] {
            for id in exile::top_library_cards(self, player, nonlands[player.index()]) {
                self.record_zone_reveal(
                    self.state.objects[id as usize].card,
                    player,
                    Zone::Library,
                );
                revealed.push(self.object_ref(id));
                if self.current_kinds(id) & crate::cards::PERMANENT_KINDS != 0 {
                    let mut movement = self.entry_move(id, Zone::Battlefield, false);
                    movement.public_origin = true;
                    moves.push(movement);
                }
            }
        }
        if !revealed.is_empty() {
            self.state
                .active_resolution_mut()
                .facts
                .get_or_insert_with(Default::default)
                .revealed_library_batch =
                Some(RevealedLibraryRemainder::Graveyard(revealed.into()));
        }
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }
    pub(super) fn reveal_top_lands_to_battlefield_tapped(&mut self, owner: Player, count: u128) {
        let count = usize::try_from(count).unwrap_or(usize::MAX);
        let ids: Vec<_> = self.state.players[owner.index()]
            .library
            .iter()
            .rev()
            .copied()
            .filter(|&id| self.state.objects[id as usize].is_card())
            .take(count)
            .collect();
        let mut moves = Vec::new();
        let mut remainder = Vec::new();
        for id in ids {
            let card = self.state.objects[id as usize].card;
            self.record_zone_reveal(card, owner, Zone::Library);
            if card.is_land() {
                let mut movement = self.entry_move(id, Zone::Battlefield, true);
                movement.public_origin = true;
                movement.reveal_hand = true;
                moves.push(movement);
            } else {
                remainder.push(self.object_ref(id));
            }
        }

        let resolution = self.state.active_resolution_mut();
        resolution.milled.clear();
        if !remainder.is_empty() {
            resolution
                .facts
                .get_or_insert_with(Default::default)
                .revealed_library_batch = Some(RevealedLibraryRemainder::BottomRandom {
                owner,
                cards: remainder.into(),
            });
        }
        if !moves.is_empty() {
            self.stage_entries_remembering_objects(moves, Zone::Battlefield, None);
        }
    }

    pub(super) fn finish_revealed_library_batch(&mut self) -> bool {
        let Some(remainder) = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .facts
            .as_mut()
            .and_then(|facts| facts.revealed_library_batch.take())
        else {
            return false;
        };
        let revealed = match remainder {
            RevealedLibraryRemainder::Graveyard(revealed) => revealed,
            RevealedLibraryRemainder::BottomRandom { owner, cards } => {
                let mut cards: Vec<_> = cards
                    .iter()
                    .copied()
                    .filter(|object| {
                        let card = &self.state.objects[object.card as usize];
                        card.zone == Zone::Library
                            && card.owner == owner
                            && self.object_ref(object.card) == *object
                    })
                    .collect();
                self.state.rng.shuffle(&mut cards);
                self.bottom_library_remainder(owner, &cards);
                self.remember_revealed_library_singleton(owner, &cards);
                return true;
            }
        };
        // Evaluate the remainder after entry: an Aura with no legal attachment
        // still in its library belongs to the second move (CR 303.4g).
        let moves: Vec<_> = revealed
            .iter()
            .filter(|reference| {
                self.object_ref(reference.card) == **reference
                    && self.state.objects[reference.card as usize].zone == Zone::Library
            })
            .map(|reference| {
                let mut movement = self.entry_move(reference.card, Zone::Graveyard, false);
                movement.public_origin = true;
                movement
            })
            .collect();
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
        true
    }
    pub(super) fn reveal_top_land_or_cast(&mut self, item: &SpellView, cost: ManaCost) -> bool {
        let Some(reveal) = self.reveal_top_for(item) else {
            return false;
        };
        let object = reveal.revealed.object;
        self.record_zone_reveal(reveal.revealed.card, item.controller, Zone::Library);
        self.state.library_top.get_or_insert_default().reveal = Some(reveal);
        if self.current_kinds(object.card) & 2 != 0 {
            let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
            movement.controller = item.controller;
            movement.public_origin = true;
            self.stage_entries(vec![movement], None);
            return false;
        }
        self.offer_exact_free_cast(item.controller, object, Zone::Library, None);
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast")
            .alternative_cost = Some(cost);
        true
    }

    pub(super) fn reveal_top_transform_source_if(
        &mut self,
        item: &SpellView,
        filter: LibrarySelectionFilter,
    ) {
        let Some(reveal) = self.reveal_top_for(item) else {
            return;
        };
        let id = reveal.revealed.object.card;
        self.record_zone_reveal(reveal.revealed.card, reveal.player, Zone::Library);
        self.state.library_top.get_or_insert_default().reveal = Some(reveal);
        if self.library_selection_matches(filter, id, self.source_chosen_creature_type(item)) {
            self.transform_source(item);
        }
    }
    fn reveal_exact_top_publicly(&mut self, item: &SpellView) -> Option<RevealedLibraryCard> {
        let reveal = self.reveal_top_for(item)?;
        let revealed = reveal.revealed;
        self.record_zone_reveal(revealed.card, reveal.player, Zone::Library);
        self.state.library_top.get_or_insert_default().reveal = Some(reveal);
        Some(revealed)
    }

    pub(super) fn reveal_top_remember_mana_value(&mut self, item: &SpellView) {
        let value = self
            .reveal_exact_top_publicly(item)
            .map_or(0, |top| self.object_mana_value(top.object.card));
        self.state.active_resolution_mut().moved_count = Some(value);
    }

    pub(super) fn reveal_each_library_top(&mut self) {
        let mut revealed = Vec::with_capacity(2);
        for player in [self.state.active, self.state.active.other()] {
            if let Some(id) = self.top_library_card(player) {
                let object = self.object_ref(id);
                self.remember_library_top(player, object);
                self.record_zone_reveal(
                    self.state.objects[id as usize].card,
                    player,
                    Zone::Library,
                );
                revealed.push(object);
            }
        }
        self.state.active_resolution_mut().remembered_objects = Some(revealed.into());
    }

    pub(super) fn put_remembered_library_cards_into_graveyards(&mut self) {
        let revealed = self.state.active_resolution_mut().remembered_objects.take();
        let cards: Vec<_> = revealed
            .iter()
            .flat_map(|objects| objects.iter())
            .filter_map(|&object| {
                (self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Library)
                    .then_some(object.card)
            })
            .collect();
        if !cards.is_empty() {
            let events = self.move_objects_raw(&cards, Zone::Graveyard);
            self.finish_zone_events(&events, &[]);
        }
    }

    pub(super) fn reveal_top_land_to_battlefield_else_hand(&mut self, item: &SpellView) {
        let Some(revealed) = self.reveal_exact_top_publicly(item) else {
            return;
        };
        let id = revealed.object.card;
        if revealed.card.is_land() {
            let mut movement = self.entry_move(id, Zone::Battlefield, false);
            movement.public_origin = true;
            movement.reveal_hand = true;
            self.stage_entries(vec![movement], None);
        } else {
            self.move_revealed_top_to_hand(id);
        }
    }

    pub(super) fn reveal_top_remember_creature_stats(&mut self, item: &SpellView) {
        let stats = self
            .reveal_exact_top_publicly(item)
            .filter(|revealed| revealed.card.is_creature())
            .map(|revealed| self.stats(revealed.object.card));
        self.state
            .active_resolution_mut()
            .facts
            .get_or_insert_with(Default::default)
            .revealed_creature_stats = stats;
    }

    pub(super) fn reveal_top_move_if(
        &mut self,
        item: &SpellView,
        matches: impl FnOnce(&Self, RevealedLibraryCard) -> bool,
    ) -> bool {
        let Some(reveal) = self.reveal_top_for(item) else {
            return false;
        };
        let revealed = reveal.revealed;
        self.state.library_top.get_or_insert_default().reveal = Some(reveal);
        if matches(self, revealed) {
            self.move_revealed_top_to_hand(revealed.object.card);
            false
        } else {
            true
        }
    }

    fn reveal_top_mana_value(&mut self, item: &SpellView) -> Option<(CardId, i128)> {
        let reveal = self.reveal_top_for(item)?;
        let id = reveal.revealed.object.card;
        let amount = i128::from(self.object_mana_value(id));
        self.state.library_top.get_or_insert_default().reveal = Some(reveal);
        Some((id, amount))
    }

    pub(super) fn start_revealed_top_damage_offer(&mut self, item: &SpellView) -> bool {
        if self.reveal_top_mana_value(item).is_none() {
            return false;
        }
        self.state.pending = Pending::EffectOptional {
            player: item.controller.other(),
            skip_to: self.state.active_resolution().pc,
        };
        true
    }

    pub(super) fn complete_revealed_top_damage_offer(&mut self, accept: bool) -> bool {
        if !matches!(
            self.previous_resolution_instruction(),
            Some(Instruction::RevealTopOpponentMayMillForDamage)
        ) {
            return false;
        }
        let item = &self.state.active_resolution().item;
        let Some(event) = self
            .state
            .library_top
            .as_ref()
            .and_then(|top| top.reveal.as_ref())
        else {
            return true;
        };
        let object = event.revealed.object;
        if item.source.map(|s| s.object) != Some(event.source)
            || event.player != item.controller
            || self.top_library_card(item.controller) != Some(object.card)
            || self.object_ref(object.card) != object
        {
            return true;
        }
        if accept {
            let damage = DamageEvent {
                source: self.program_damage_source(item),
                target: Target::Player(item.controller.other()),
                amount: i128::from(self.object_mana_value(object.card)),
                combat: false,
                preventable: true,
            };
            self.move_object(object.card, Zone::Graveyard);
            if damage.amount > 0 {
                self.apply_damage_batch(&[damage]);
            }
        } else {
            self.move_revealed_top_to_hand(object.card);
        }
        true
    }

    fn reveal_top_to_hand_mana_value(&mut self, item: &SpellView) -> Option<i128> {
        let (id, amount) = self.reveal_top_mana_value(item)?;
        self.move_revealed_top_to_hand(id);
        Some(amount)
    }

    pub(super) fn reveal_top_gain_mana_value(&mut self, item: &SpellView) {
        if let Some((_, amount)) = self.reveal_top_mana_value(item) {
            self.gain_life(item.controller, amount);
        }
    }

    pub(super) fn reveal_top_to_hand_lose_mana_value(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
    ) {
        if let Some(amount) = self.reveal_top_to_hand_mana_value(item) {
            for player in self.program_players(players, item) {
                self.lose_life(player, amount);
            }
        }
    }

    pub(super) fn reveal_top_to_hand_drain_mana_value(&mut self, item: &SpellView) {
        if let Some(amount) = self.reveal_top_to_hand_mana_value(item) {
            for player in self.program_players(PlayerSet::Opponent, item) {
                self.lose_life(player, amount);
            }
            self.gain_life(item.controller, amount);
        }
    }

    pub(super) fn reveal_and_remember_top(
        &mut self,
        item: &SpellView,
    ) -> Option<RevealedLibraryCard> {
        let top = self.reveal_exact_top_publicly(item);
        self.state.active_resolution_mut().remembered_objects =
            top.as_ref().map(|card| vec![card.object].into());
        top
    }

    pub(super) fn deploy_revealed_top_with_characteristics(
        &mut self,
        item: &SpellView,
        addition: crate::cards::CharacteristicAddition,
        counter: CounterKind,
    ) {
        let Some(top) = self.remembered_library_top(item.controller) else {
            return;
        };
        let Some(source) = item.source else { return };
        let mut movement = self.entry_move(top.card, Zone::Battlefield, false);
        movement.controller = item.controller;
        // The reveal makes the face public, never the underlying library
        // reference used by copy, life and counter replacement prompts.
        movement.effect_counter = Some((counter, 1));
        // The type change begins with this incarnation and is independent
        // of the fate of the marker (including replacement or removal).
        movement.return_modification = Some((ReturnKind::Characteristics(addition), source.object));
        self.stage_entries(vec![movement], None);
    }

    pub(super) fn remembered_library_top(&self, player: Player) -> Option<ObjectRef> {
        let object = *self
            .state
            .active_resolution()
            .remembered_objects
            .as_ref()?
            .first()?;
        (self.top_library_card(player) == Some(object.card)
            && self.object_ref(object.card) == object)
            .then_some(object)
    }

    pub(super) fn copy_revealed_top_to_others(&mut self, item: &SpellView) {
        if let Some(top) = self.remembered_library_top(item.controller)
            && let Some(source) = item.source
        {
            let card = self.state.objects[top.card as usize].card;
            self.copy_to_controlled_cohort(
                item.controller,
                source.object,
                CopyRecipe::new(card),
                temporary_copy::ControlledCopyCohort::OtherCreatures {
                    nonlegendary: false,
                },
            );
        }
    }

    pub(super) fn start_public_top_deployment(&mut self, item: &SpellView, maximum: u64) -> bool {
        let Some(reveal) = self.reveal_top_for(item) else {
            return false;
        };
        let top = reveal.revealed.object;
        self.record_zone_reveal(reveal.revealed.card, item.controller, Zone::Library);
        self.state.library_top.get_or_insert_default().reveal = Some(reveal);
        if self.object_mana_value(top.card) > maximum
            || !self.can_offer_permanent_entry(top.card, item.controller)
        {
            self.move_revealed_top_to_hand(top.card);
            return false;
        }
        self.start_top_type_selection(
            item,
            crate::cards::LibraryPickDestination::Battlefield,
            crate::cards::PERMANENT_KINDS,
            true,
        )
    }

    pub(super) fn reveal_top_copy_creature_on_source_until_end(
        &mut self,
        item: &SpellView,
        keywords: Keywords,
    ) {
        let player = item.controller;
        let Some(top) = self.top_library_card(player) else {
            return;
        };
        let card = self.state.objects[top as usize].card;
        self.remember_library_top(player, self.object_ref(top));
        self.record_zone_reveal(card, player, Zone::Library);
        if card.is_creature()
            && let Some(source) = item.source
        {
            let recipe = CopyRecipe::new(card).with_exceptions(CopyExceptions {
                add_keywords: keywords,
                ..CopyExceptions::NONE
            });
            self.apply_temporary_copy(source.object, recipe, CopyDeadline::EndOfTurn);
        }
    }

    pub(super) fn reveal_target_tops_to_hand_lose_other_mana_value(&mut self, item: &SpellView) {
        let plan = self.target_spec(item);
        let legal = [Player::P0, Player::P1].map(|player| {
            item.targets.iter().any(|target| {
                target.target == Target::Player(player)
                    && plan.group(target.group).is_some_and(|group| {
                        self.item_target_matches(item, group.rule, target.target)
                    })
            })
        });
        let order = [self.state.active, self.state.active.other()];
        let tops: [Option<(ObjectRef, Card, u64)>; 2] = [Player::P0, Player::P1].map(|player| {
            if !legal[player.index()] {
                return None;
            }
            let id = self.top_library_card(player)?;
            Some((
                self.object_ref(id),
                self.state.objects[id as usize].card,
                self.object_mana_value(id),
            ))
        });
        for player in order {
            if let Some((object, card, _)) = tops[player.index()] {
                self.remember_library_top(player, object);
                self.record_zone_reveal(card, player, Zone::Library);
            }
        }
        self.lose_life_simultaneously(std::array::from_fn(|i| {
            if legal[i] {
                tops[1 - i].map_or(0, |(_, _, value)| i128::from(value))
            } else {
                0
            }
        }));
        let cards: Vec<_> = order
            .into_iter()
            .filter_map(|player| tops[player.index()].map(|(object, _, _)| object))
            .filter(|object| {
                self.object_ref(object.card) == *object
                    && self.state.objects[object.card as usize].zone == Zone::Library
            })
            .map(|object| object.card)
            .collect();
        let events = self.move_objects_raw(&cards, Zone::Hand);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn reveal_top_to_hand_others_to_graveyard(
        &mut self,
        player: Player,
        amount: u16,
        qualifies: impl Fn(&Game, CardId) -> bool,
    ) {
        let top = exile::top_library_cards(self, player, u128::from(amount));
        let mut moves = Vec::with_capacity(top.len());
        for id in top {
            self.record_zone_reveal(self.state.objects[id as usize].card, player, Zone::Library);
            let matches = qualifies(self, id);
            let destination = if matches { Zone::Hand } else { Zone::Graveyard };
            let mut movement = self.entry_move(id, destination, false);
            movement.public_origin = true;
            movement.reveal_hand = matches;
            moves.push(movement);
        }
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }

    pub(super) fn reveal_top_matches_name(
        &mut self,
        item: &SpellView,
        name: Option<crate::CardName>,
    ) -> bool {
        let Some(event) = self.reveal_top_for(item) else {
            return false;
        };
        let matched =
            name.is_some_and(|name| name.matches(self.object_name(event.revealed.object.card)));
        self.state.library_top.get_or_insert_default().reveal = Some(event);
        matched
    }

    pub(super) fn reveal_top_draw_if(
        &mut self,
        item: &SpellView,
        qualifies: impl FnOnce(&Game, CardId, Card) -> bool,
    ) {
        let Some(mut event) = self.reveal_top_for(item) else {
            return;
        };
        let id = event.revealed.object.card;
        if qualifies(self, id, event.revealed.card) {
            self.draw_many(event.player, 1);
            let result = self.object_ref(id);
            if result != event.revealed.object && self.state.objects[id as usize].zone == Zone::Hand
            {
                event.drawn = Some(result);
                self.remember_public_hand(result);
            }
        }
        // Reveal is public even if this ordinary draw completes within one action.
        self.state.library_top.get_or_insert_default().reveal = Some(event);
    }
    pub(super) fn exile_top_play_boost_source(
        &mut self,
        item: &SpellView,
        subtype: &str,
        power: i32,
        toughness: i32,
    ) {
        let Some(top) = self.top_library_card(item.controller) else {
            return;
        };
        let events = self.move_objects_raw(&[top], Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                self.grant_exile_play_permission(item.controller, event.after, false);
                if self.state.objects[event.after.card as usize]
                    .card
                    .has_subtype(subtype)
                    && self.on_battlefield(
                        item.source.or_rollback("library effect requires source").id,
                    )
                    && self.object_ref(item.source.or_rollback("library effect requires source").id)
                        == item
                            .source
                            .or_rollback("library effect requires source")
                            .object
                {
                    self.state.objects
                        [item.source.or_rollback("library effect requires source").id as usize]
                        .growth += Stats {
                        power: i128::from(power),
                        toughness: i128::from(toughness),
                    };
                }
            }
        }
        self.finish_zone_events(&events, &[]);
    }
}
