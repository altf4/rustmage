//! Owned library selections, including public sequential picks.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{
    LibraryLook, LibraryPickDestination, LibraryRemainder, LibrarySelectionCount,
    LibrarySelectionEffect, LibrarySelectionFilter, LibrarySelectionSpec,
};
fn color_pair_slot(colors: u8) -> u32 {
    if colors < 32 && colors.count_ones() == 2 {
        1 << colors
    } else {
        0
    }
}

fn creature_type_slot_mask(
    query: &characteristic_query::CharacteristicQuery<'_>,
    card: CardId,
    types: &[&str],
) -> u16 {
    let definition = query.definition(card);
    let subtypes = query.subtypes(card);
    types.iter().enumerate().fold(0, |mask, (slot, subtype)| {
        mask | ((subtypes.has(definition, subtype) as u16) << slot)
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TopLandStage {
    Hand,
    Graveyard,
    HandThenLands,
    BattlefieldOrHand,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AlternatingLibraryPick {
    Hand,
    Bottom,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AlternatingLibraryPicks {
    next: AlternatingLibraryPick,
    steps_left: u16,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LibrarySelectionCompletion {
    None,
    MayPutLookedTopInGraveyard,
    MayPutLookedTopLandOrCreature,
    InspectOnly,
    RememberHandCount,
    RememberRevealedCount,
    RevealHandsInTurnOrder,
    GainLifeForLegendary(u16),
    RememberEnteredCount(u16),
    MayTransform,
    ReflexiveEntry {
        ability: u16,
        kinds: u16,
        subtype: Option<&'static str>,
    },
    RememberExile,
    OpponentRememberExile,
    OpponentChoosesPublicHandCard,
    SacrificeEnteredAtNextOwnEndStep,
    BattlefieldFallbackToHand {
        keywords: Keywords,
        follow_public_redirect: bool,
    },
    TopLandFallbackToHand,
}

impl LibrarySelectionCompletion {
    fn chooser(self, controller: Player, owner: Player) -> Player {
        match self {
            Self::RevealHandsInTurnOrder => owner,
            Self::OpponentRememberExile | Self::OpponentChoosesPublicHandCard => controller.other(),
            _ => controller,
        }
    }

    fn tracks_hand_selection(self) -> bool {
        matches!(
            self,
            Self::RememberHandCount | Self::GainLifeForLegendary(_)
        )
    }

    fn preserves_private_keep_look(self, spec: LibrarySelectionSpec, public: bool) -> bool {
        !public
            && spec.remainder == LibraryRemainder::Keep
            && matches!(
                self,
                Self::MayPutLookedTopInGraveyard
                    | Self::MayPutLookedTopLandOrCreature
                    | Self::InspectOnly
                    | Self::RememberEnteredCount(_)
            )
    }

    fn follows_public_entry_redirect(self) -> bool {
        matches!(
            self,
            Self::BattlefieldFallbackToHand {
                follow_public_redirect: true,
                ..
            } | Self::TopLandFallbackToHand
        )
    }
}

trait LibraryOptions {
    fn offers_optional_entry(self) -> bool;
    fn offers_common_destination(self) -> bool;
}

impl LibraryOptions for LibraryPickDestination {
    fn offers_optional_entry(self) -> bool {
        matches!(
            self,
            Self::MayEnterBattlefieldOnOwnTurn | Self::MayEnterBattlefield { .. }
        )
    }
    fn offers_common_destination(self) -> bool {
        matches!(self, Self::HandOrBattlefieldAtAmount { .. })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LibrarySelection {
    alternating: Option<AlternatingLibraryPicks>,
    other_reveal: Option<Box<LibrarySelection>>,
    pub top_land: Option<TopLandStage>,
    pub spec: LibrarySelectionSpec,
    pub owner: Player,
    completion: LibrarySelectionCompletion,
    entered: legality_work::Rows<ObjectRef>,
    pub transform_pending: bool,
    pub destination: LibraryPickDestination,
    /// The selected card is excluded from “the rest” even if its move is prevented.
    pub exclude_selected_from_remainder: bool,
    pub public: bool,
    pub entering: bool,
    pub remaining: legality_work::Rows<ObjectRef>,
    pub eligible: legality_work::Rows<ObjectRef>,
    pub selected: legality_work::Rows<ObjectRef>,
    pub bottom: legality_work::Rows<ObjectRef>,
    pub minimum: usize,
    pub maximum: usize,
    pub ordering: bool,
    pub random: bool,
    pub available_colors: Option<u8>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl LibrarySelection {
    pub(super) fn earlier_public_reveal(&self) -> Option<&[ObjectRef]> {
        self.other_reveal
            .as_ref()
            .map(|frame| frame.selected.as_slice())
            .filter(|cards| !cards.is_empty())
    }

    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.other_reveal.as_ref().map_or(0, |other| other.bytes())
            + (self.remaining.len()
                + self.eligible.len()
                + self.selected.len()
                + self.bottom.len()
                + self.entered.len())
                * std::mem::size_of::<ObjectRef>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct LibrarySelectionView {
    pub remaining: Vec<ObjectView>,
    pub candidates: Vec<ObjectRef>,
    pub selected: Vec<ObjectView>,
    pub bottom: Vec<ObjectView>,
    pub minimum: usize,
    pub maximum: usize,
    pub ordering: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub random: bool,
    pub available_colors: Option<u8>,
    pub reveal: bool,
    pub public: bool,
    /// Each player privately sees their own cards while selection proceeds in turn order.
    #[serde(skip_serializing_if = "is_false")]
    pub simultaneous_look: bool,
    /// Other owner's simultaneous look, in library order, when the viewer can see both.
    /// Candidate actions still belong exclusively to the pending selection.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub other_private_look: Vec<ObjectView>,
    pub destination: &'static str,
    pub remainder: &'static str,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn is_false(value: &bool) -> bool {
    !value
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct EntryTransformChoiceView {
    pub object: ObjectView,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn resolution_card_type(&self) -> Option<crate::cards::CardTypeChoice> {
        self.state.resolving.as_ref()?.facts.as_ref()?.card_type
    }
    pub(super) fn library_selection_matches(
        &self,
        filter: LibrarySelectionFilter,
        id: CardId,
        chosen_type: Option<crate::cards::CreatureType>,
    ) -> bool {
        let c = self.state.objects[id as usize].card;
        let words = self
            .state
            .resolving
            .as_ref()
            .map_or_else(TextChanges::default, |frame| frame.item.words());
        linear::evaluate(
            filter,
            |filter| match filter {
                LibrarySelectionFilter::AnyOf(rows) => linear::Term::Any(rows),
                LibrarySelectionFilter::AllOf(rows) => linear::Term::All(rows),
                _ => linear::Term::Leaf,
            },
            |filter| match filter {
                LibrarySelectionFilter::ResolutionChosenCardType => self
                    .resolution_card_type()
                    .is_some_and(|kind| kind.matches(self.current_kinds(id), c)),
                LibrarySelectionFilter::SourceChosenCreatureType => {
                    chosen_type.is_some_and(|kind| self.has_subtype(id, kind.name()))
                }
                LibrarySelectionFilter::Historic => {
                    ability_world::CharacteristicWorld::historic(self, id)
                }
                LibrarySelectionFilter::Legendary => {
                    ability_world::CharacteristicWorld::legendary(self, id)
                }
                LibrarySelectionFilter::Snow => ability_world::CharacteristicWorld::snow(self, id),
                LibrarySelectionFilter::Nonlegendary => {
                    !ability_world::CharacteristicWorld::legendary(self, id)
                }
                LibrarySelectionFilter::DoubleFaced => c.back_face().is_some(),
                LibrarySelectionFilter::HasX => c.x_symbols() > 0,
                LibrarySelectionFilter::HasKicker => c.has_kicker(),
                LibrarySelectionFilter::Any => true,
                LibrarySelectionFilter::Permanent => {
                    self.current_kinds(id) & crate::cards::PERMANENT_KINDS != 0
                }
                LibrarySelectionFilter::NonlandPermanent => {
                    crate::cards::nonland_permanent(self.current_kinds(id))
                }
                LibrarySelectionFilter::BasicLand => {
                    self.current_kinds(id) & crate::cards::LAND_KIND != 0 && c.is_basic_land()
                }
                LibrarySelectionFilter::ManaValueAtMost(maximum) => {
                    self.object_mana_value(id) <= maximum
                }
                LibrarySelectionFilter::ManaValueAtLeast(minimum) => {
                    self.object_mana_value(id) >= minimum
                }
                LibrarySelectionFilter::Kinds(mask) => self.current_kinds(id) & mask != 0,
                LibrarySelectionFilter::ExcludingKinds(mask) => self.current_kinds(id) & mask == 0,
                LibrarySelectionFilter::Subtype(subtype) => {
                    self.has_subtype(id, words.subtype(subtype))
                }
                LibrarySelectionFilter::SharesSourceCreatureType => {
                    use ability_world::CharacteristicWorld;
                    let Some(source) = self.state.resolving.as_ref().and_then(|r| r.item.source)
                    else {
                        return false;
                    };
                    let query = self.characteristic_query();
                    let types = if self.on_battlefield(source.id)
                        && self.object_ref(source.id) == source.object
                    {
                        query
                            .subtypes(source.id)
                            .creature_type_set(query.definition(source.id))
                    } else {
                        source
                            .facts
                            .granted_subtypes
                            .creature_type_set(source.facts.card)
                    };
                    types.intersects(query.subtypes(id).creature_type_set(query.definition(id)))
                }
                LibrarySelectionFilter::NonSubtype(subtype) => {
                    !self.has_subtype(id, words.subtype(subtype))
                }
                LibrarySelectionFilter::Keyword(keyword) => {
                    self.keywords(id).contains(words.keywords(keyword))
                }
                LibrarySelectionFilter::Color(color) => {
                    ability_world::CharacteristicWorld::colors(self, id)
                        & (1 << words.color(color).index())
                        != 0
                }
                LibrarySelectionFilter::ColorCount(count) => {
                    count.matches(ability_world::CharacteristicWorld::colors(self, id))
                }
                LibrarySelectionFilter::AnyOf(_) | LibrarySelectionFilter::AllOf(_) => {
                    unreachable!()
                }
                LibrarySelectionFilter::CreaturePowerAtMost(power) => {
                    c.is_creature() && self.stats(id).power <= i128::from(power)
                }
            },
        )
    }
    pub(super) fn start_top_type_selection(
        &mut self,
        item: &SpellView,
        destination: LibraryPickDestination,
        selected_kinds: u16,
        public: bool,
    ) -> bool {
        let stage = match destination {
            LibraryPickDestination::Hand => TopLandStage::Hand,
            LibraryPickDestination::Battlefield | LibraryPickDestination::BattlefieldTapped => {
                TopLandStage::BattlefieldOrHand
            }
            _ => unreachable!("top land selection destination"),
        };
        let owner = item.controller;
        let Some(id) = self.top_library_card(owner) else {
            return false;
        };
        let object = self.object_ref(id);
        let kinds = self.current_kinds(id);
        let matches_type = kinds & selected_kinds != 0;
        let battlefield = stage == TopLandStage::BattlefieldOrHand;
        let eligible = matches_type
            && (!battlefield
                || !ability_world::CharacteristicWorld::battlefield_entry_prohibited(
                    self, id, kinds, false,
                ));
        if !public {
            self.remember_private_library_top(owner, owner, object);
        }
        self.state.active_resolution_mut().selection = Some(Box::new(LibrarySelection {
            // Ineligible hidden cards still take the same first decision. The
            // opponent must not infer the hidden card type from resolution pacing.
            alternating: None,
            other_reveal: None,
            top_land: Some(stage),
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: true,
                reveal: public || matches_type && !battlefield,
                remainder: LibraryRemainder::Keep,
            },
            owner,
            completion: LibrarySelectionCompletion::None,
            entered: Default::default(),
            transform_pending: false,
            destination,
            exclude_selected_from_remainder: true,
            public,
            entering: false,
            remaining: vec![object].into(),
            eligible: if eligible {
                vec![object].into()
            } else {
                Default::default()
            },
            selected: Default::default(),
            bottom: Default::default(),
            minimum: 0,
            maximum: 1,
            ordering: false,
            random: false,
            available_colors: None,
        }));
        self.state.pending = Pending::EffectLibrarySelection { player: owner };
        true
    }
    pub(super) fn start_top_hand_then_lands(
        &mut self,
        item: &SpellView,
        amount: AmountValue,
    ) -> bool {
        let pending = self.start_library_selection(
            item,
            LibrarySelectionEffect::to_hand(
                LibraryLook::Amount(amount),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Keep,
                },
            ),
        );
        if pending {
            self.state
                .active_resolution_mut()
                .selection
                .as_mut()
                .or_rollback("selection")
                .top_land = Some(TopLandStage::HandThenLands);
        }
        pending
    }
    pub(super) fn start_library_selection(
        &mut self,
        item: &SpellView,
        effect: LibrarySelectionEffect,
    ) -> bool {
        self.start_library_selection_completion(item, effect, LibrarySelectionCompletion::None)
    }

    pub(super) fn start_top_land_or_creature(
        &mut self,
        item: &SpellView,
        amount: AmountValue,
    ) -> bool {
        self.start_library_selection_completion(
            item,
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(1 | 2),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Keep,
                },
                look: LibraryLook::Fixed(1),
                destination: LibraryPickDestination::Battlefield,
                public: false,
                maximum_mana_value: Some(amount),
            },
            LibrarySelectionCompletion::MayPutLookedTopLandOrCreature,
        )
    }

    fn reveal_through_first_library_creature(
        &mut self,
        player: Player,
    ) -> (Vec<ObjectRef>, Option<CardId>) {
        let mut revealed = Vec::new();
        let mut entrant = None;
        for &id in self.state.players[player.index()].library.iter().rev() {
            let object = &self.state.objects[id as usize];
            if object.is_card() {
                revealed.push(self.object_ref(id));
                if self.is_creature(id) {
                    entrant = Some(id);
                    break;
                }
            }
        }
        for reference in &revealed {
            let card = self.state.objects[reference.card as usize].card;
            self.record_zone_reveal(card, player, Zone::Library);
        }
        (revealed, entrant)
    }

    pub(super) fn reveal_and_deploy_first_library_creature(&mut self, player: Player) {
        let (revealed, entrant) = self.reveal_through_first_library_creature(player);
        // Entry choices can outlast the reveal journal while this card stays on top.
        if let Some(&top) = revealed.first() {
            self.remember_library_top(player, top);
        }
        if let Some(card) = entrant {
            let mut movement = self.entry_move(card, Zone::Battlefield, false);
            movement.controller = player;
            movement.public_origin = true;
            self.stage_revealed_library_entry(movement, player, revealed.into_boxed_slice());
        } else {
            self.shuffle_library_cards(player);
            self.remember_revealed_library_singleton(player, &revealed);
        }
    }

    pub(super) fn reveal_until_creature_set_source_base_until_next_turn(
        &mut self,
        item: &SpellView,
        multiplier: i32,
    ) {
        let player = item.controller;
        let (mut revealed, creature) = self.reveal_through_first_library_creature(player);
        let stats = creature.map_or_else(Stats::default, |id| self.stats(id));
        let multiplier = i128::from(multiplier);
        self.set_source_base_until_next_turn(
            item,
            Stats {
                power: stats
                    .power
                    .checked_mul(multiplier)
                    .capacity("library creature power exhausted"),
                toughness: stats
                    .toughness
                    .checked_mul(multiplier)
                    .capacity("library creature toughness exhausted"),
            },
        );
        if !revealed.is_empty() {
            self.state.rng.shuffle(&mut revealed);
            self.forget_library_top(player);
            self.place_library_bottom(player, &revealed);
            self.remember_revealed_library_singleton(player, &revealed);
        }
    }

    pub(super) fn remember_revealed_library_singleton(
        &mut self,
        owner: Player,
        revealed: &[ObjectRef],
    ) {
        if self.library_card_position(owner, 1).is_none()
            && let Some(card) = self.top_library_card(owner)
        {
            let top = self.object_ref(card);
            if revealed.contains(&top) {
                self.remember_library_top(owner, top);
            }
        }
    }
    pub(super) fn start_library_selection_completion(
        &mut self,
        item: &SpellView,
        effect: LibrarySelectionEffect,
        completion: LibrarySelectionCompletion,
    ) -> bool {
        self.start_library_selection_for_owner(item, item.controller, effect, completion)
    }

    pub(super) fn reveal_until_match_to_battlefield(
        &mut self,
        item: &SpellView,
        filter: LibrarySelectionFilter,
    ) -> bool {
        self.start_library_selection_completion(
            item,
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilMatch(filter),
                destination: LibraryPickDestination::Battlefield,
                public: true,
                maximum_mana_value: None,
            },
            LibrarySelectionCompletion::RememberRevealedCount,
        )
    }

    pub(super) fn start_opponent_nonland_exile(&mut self, item: &SpellView, look: u16) -> bool {
        self.start_library_selection_completion(
            item,
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::ExcludingKinds(2),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::Hand,
                },
                look: LibraryLook::Fixed(look),
                destination: LibraryPickDestination::Exile,
                public: true,
                maximum_mana_value: None,
            },
            LibrarySelectionCompletion::OpponentRememberExile,
        )
    }

    pub(super) fn start_each_library_hand_reveal(
        &mut self,
        item: &SpellView,
        look: u16,
        groups: [u16; 2],
    ) -> bool {
        let effect = LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(look),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::OnePerKindGroup(groups),
                filter: LibrarySelectionFilter::Kinds(groups[0] | groups[1]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        );
        let mut next = None;
        for owner in [self.state.active.other(), self.state.active] {
            if self.start_library_selection_for_owner(
                item,
                owner,
                effect,
                LibrarySelectionCompletion::RevealHandsInTurnOrder,
            ) {
                let mut frame = self
                    .state
                    .resolving
                    .as_mut()
                    .or_rollback("active resolution")
                    .selection
                    .take()
                    .or_rollback("selection");
                frame.other_reveal = next;
                next = Some(frame);
            }
        }
        let Some(first) = next else { return false };
        self.state.pending = Pending::EffectLibrarySelection {
            player: first.owner,
        };
        self.state.active_resolution_mut().selection = Some(first);
        true
    }

    fn finish_each_library_hand_reveal(&mut self) -> bool {
        let mut frame = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .selection
            .take()
            .or_rollback("selection");
        for selected in &frame.selected {
            self.record_zone_reveal(
                self.state.objects[selected.card as usize].card,
                frame.owner,
                Zone::Library,
            );
        }
        let other = frame.other_reveal.take();
        if frame.owner == self.state.active
            && let Some(mut next) = other
        {
            next.other_reveal = Some(frame);
            self.state.pending = Pending::EffectLibrarySelection { player: next.owner };
            self.state.active_resolution_mut().selection = Some(next);
            return true;
        }
        let frames = [other, Some(frame)];
        let selected: Vec<_> = frames
            .iter()
            .flatten()
            .flat_map(|f| f.selected.iter().map(|r| r.card))
            .collect();
        let events = self.move_objects_raw(&selected, Zone::Hand);
        for event in &events {
            if event.moved
                && event.destination == Zone::Hand
                && !self.state.known_hand.contains(&event.after)
            {
                self.state.known_hand.push(event.after);
            }
        }
        self.finish_zone_events(&events, &[]);
        for group in frames.into_iter().flatten() {
            let owner = group.owner;
            if self.library_card_count(owner) > 1 && !group.remaining.is_empty() {
                self.forget_library_top(owner);
            } else if let Some(&only) = group.remaining.first()
                && self.top_library_card(owner) == Some(only.card)
            {
                self.remember_private_library_top(owner, owner, only);
            }
            self.commit_library_remainder(owner, *group);
        }
        false
    }

    pub(super) fn select_library_face_down(
        &mut self,
        item: &SpellView,
        player: PlayerSet,
        look: u16,
        count: u16,
        destination: LibraryPickDestination,
        remainder: LibraryRemainder,
    ) -> bool {
        let Some(owner) = self.program_players(player, item).next() else {
            return false;
        };
        self.start_library_selection_for_owner(
            item,
            owner,
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(count),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder,
                },
                look: LibraryLook::Fixed(look),
                destination,
                public: false,
                maximum_mana_value: None,
            },
            LibrarySelectionCompletion::None,
        )
    }

    pub(super) fn look_at_target_library_top(&mut self, item: &SpellView, count: u16) -> bool {
        let Some(owner) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        self.start_library_selection_for_owner(
            item,
            owner,
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(0),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Keep,
                },
                look: LibraryLook::Fixed(count),
                destination: LibraryPickDestination::Top,
                public: false,
                maximum_mana_value: None,
            },
            LibrarySelectionCompletion::InspectOnly,
        )
    }

    pub(super) fn look_at_target_top_for_graveyard(&mut self, item: &SpellView) -> bool {
        let Some(owner) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        self.start_library_selection_for_owner(
            item,
            owner,
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Keep,
                },
                look: LibraryLook::Fixed(1),
                destination: LibraryPickDestination::Graveyard,
                public: false,
                maximum_mana_value: None,
            },
            LibrarySelectionCompletion::MayPutLookedTopInGraveyard,
        )
    }

    pub(super) fn start_opponent_revealed_hand_pick(
        &mut self,
        item: &SpellView,
        counter: CounterKind,
    ) -> bool {
        self.start_library_selection_completion(
            item,
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::ExileWithCounter(counter),
                },
                look: LibraryLook::Fixed(2),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            },
            LibrarySelectionCompletion::OpponentChoosesPublicHandCard,
        )
    }

    fn start_library_selection_for_owner(
        &mut self,
        item: &SpellView,
        owner: Player,
        effect: LibrarySelectionEffect,
        completion: LibrarySelectionCompletion,
    ) -> bool {
        let remembers_hand = completion.tracks_hand_selection();
        let remembers_reveal = completion == LibrarySelectionCompletion::RememberRevealedCount;
        match completion {
            LibrarySelectionCompletion::None
            | LibrarySelectionCompletion::MayPutLookedTopInGraveyard
            | LibrarySelectionCompletion::MayPutLookedTopLandOrCreature
            | LibrarySelectionCompletion::InspectOnly
            | LibrarySelectionCompletion::RevealHandsInTurnOrder => {}
            LibrarySelectionCompletion::BattlefieldFallbackToHand { .. }
            | LibrarySelectionCompletion::TopLandFallbackToHand => {
                unreachable!("assigned after the destination choice")
            }
            LibrarySelectionCompletion::RememberHandCount
            | LibrarySelectionCompletion::GainLifeForLegendary(_)
            | LibrarySelectionCompletion::OpponentChoosesPublicHandCard => {
                assert_eq!(effect.destination, LibraryPickDestination::Hand);
            }
            LibrarySelectionCompletion::RememberEnteredCount(_)
            | LibrarySelectionCompletion::RememberRevealedCount => {
                assert!(matches!(
                    effect.destination,
                    LibraryPickDestination::Battlefield | LibraryPickDestination::BattlefieldTapped
                ));
                self.state.active_resolution_mut().moved_count = Some(0);
            }
            LibrarySelectionCompletion::OpponentRememberExile
            | LibrarySelectionCompletion::RememberExile => {
                assert_eq!(effect.destination, LibraryPickDestination::Exile);
                self.state.active_resolution_mut().milled.clear();
            }
            LibrarySelectionCompletion::MayTransform
            | LibrarySelectionCompletion::ReflexiveEntry { .. } => {
                assert_eq!(effect.destination, LibraryPickDestination::Battlefield);
            }
            LibrarySelectionCompletion::SacrificeEnteredAtNextOwnEndStep => {
                assert_eq!(effect.destination, LibraryPickDestination::Battlefield);
                assert_eq!(effect.spec.filter, LibrarySelectionFilter::Kinds(2));
            }
        }
        assert!(
            completion != LibrarySelectionCompletion::MayTransform
                || effect.spec.count == LibrarySelectionCount::Fixed(1)
        );
        let chooser = completion.chooser(item.controller, owner);
        let mut spec = effect.spec;
        if let LibrarySelectionCount::DistinctCreatureTypes(types) = spec.count {
            assert!(
                spec.optional,
                "distinct creature types are an up-to selection"
            );
            assert!(
                types.len() <= u16::BITS as usize,
                "creature type slot capacity"
            );
            assert!(
                types
                    .iter()
                    .enumerate()
                    .all(|(index, ty)| !types[..index].contains(ty))
            );
        }
        if spec.count == LibrarySelectionCount::DistinctNoncreatureSpellTypesThisTurn {
            spec.count = LibrarySelectionCount::DistinctCardTypes(
                self.state.players[chooser.index()]
                    .turn_facts
                    .noncreature_spell_kinds,
            );
        }
        let chosen_type = self.source_chosen_creature_type(item);
        let strict_bound = match effect.look {
            LibraryLook::UntilMatchBelowManaValue { bound, .. } => {
                Some((self.item_amount(bound, item), std::cmp::Ordering::Less))
            }
            LibraryLook::UntilMatchAboveManaValue { bound, .. } => {
                Some((self.item_amount(bound, item), std::cmp::Ordering::Greater))
            }
            _ => None,
        };
        let within_strict_bound = |game: &Self, id| {
            strict_bound.is_none_or(|(bound, ordering)| {
                u128::from(game.object_mana_value(id)).cmp(&bound) == ordering
            })
        };
        let limit = match effect.look {
            LibraryLook::Fixed(n) => usize::from(n),
            LibraryLook::Amount(value) => {
                usize::try_from(self.item_amount(value, item)).unwrap_or(usize::MAX)
            }
            LibraryLook::ChosenX => usize::try_from(item.x.unwrap_or(0)).unwrap_or(usize::MAX),
            LibraryLook::UntilCount { amount, .. } | LibraryLook::UntilNonlandCount(amount) => {
                let requested = self.item_amount(amount, item);
                if requested == 0 {
                    0
                } else {
                    let mut count = 0u128;
                    self.state.players[owner.index()]
                        .library
                        .iter()
                        .rev()
                        .filter(|&&id| self.state.objects[id as usize].is_card())
                        .position(|&id| {
                            let current_kinds = self.current_kinds(id);
                            let matches = match effect.look {
                                LibraryLook::UntilCount { kinds, .. } => current_kinds & kinds != 0,
                                _ => current_kinds & 2 == 0,
                            };
                            if matches {
                                count += 1;
                            }
                            count >= requested
                        })
                        .map_or(usize::MAX, |at| at + 1)
                }
            }
            LibraryLook::UntilKindsCount { kinds, count } => {
                if count == 0 {
                    0
                } else {
                    self.state.players[owner.index()]
                        .library
                        .iter()
                        .rev()
                        .filter(|&&id| self.state.objects[id as usize].is_card())
                        .enumerate()
                        .filter(|(_, id)| self.current_kinds(**id) & kinds != 0)
                        .nth(usize::from(count - 1))
                        .map_or(usize::MAX, |(at, _)| at + 1)
                }
            }
            LibraryLook::UntilMatch(filter)
            | LibraryLook::UntilMatchBelowManaValue { filter, .. }
            | LibraryLook::UntilMatchAboveManaValue { filter, .. } => self.state.players
                [owner.index()]
            .library
            .iter()
            .rev()
            .filter(|&&id| self.state.objects[id as usize].is_card())
            .position(|&id| {
                within_strict_bound(self, id)
                    && self.library_selection_matches(filter, id, chosen_type)
            })
            .map_or(usize::MAX, |at| at + 1),
            LibraryLook::UntilKinds(kinds) => self.state.players[owner.index()]
                .library
                .iter()
                .rev()
                .filter(|&&id| self.state.objects[id as usize].is_card())
                .position(|&id| self.current_kinds(id) & kinds != 0)
                .map_or(usize::MAX, |at| at + 1),
        };
        if matches!(
            spec.remainder,
            LibraryRemainder::OneToGraveyardThenLastToBottom
                | LibraryRemainder::OneToBottomThenExileLastToPlay
        ) {
            assert!(limit <= 3);
            assert_eq!(effect.destination, LibraryPickDestination::Hand);
            assert_eq!(spec.count, LibrarySelectionCount::Fixed(1));
            assert_eq!(spec.filter, LibrarySelectionFilter::Any);
            assert!(!spec.optional && effect.maximum_mana_value.is_none());
        }
        let maximum_mana_value = effect.maximum_mana_value.map(|v| self.item_amount(v, item));
        if remembers_hand {
            self.state.active_resolution_mut().moved_count = Some(0);
        }
        let remaining: Vec<_> = self.state.players[owner.index()]
            .library
            .iter()
            .rev()
            .filter(|&&id| self.state.objects[id as usize].is_card())
            .take(limit)
            .map(|&id| self.object_ref(id))
            .collect();
        if remaining.is_empty() {
            if spec.remainder == LibraryRemainder::Shuffle {
                self.shuffle_library_cards(owner);
            }
            return false;
        }
        if remembers_reveal {
            for reference in &remaining {
                let card = self.state.objects[reference.card as usize].card;
                self.record_zone_reveal(card, owner, Zone::Library);
            }
            let count = remaining
                .len()
                .try_into()
                .capacity("reveal count exhausted");
            self.state.active_resolution_mut().moved_count = Some(count);
        }
        let public_color_pairs =
            effect.public && spec.count == LibrarySelectionCount::DistinctTwoColorPairs;
        let public_hand_pick =
            completion == LibrarySelectionCompletion::OpponentChoosesPublicHandCard;
        if public_hand_pick
            || completion == LibrarySelectionCompletion::OpponentRememberExile
            || public_color_pairs
        {
            for r in &remaining {
                self.record_zone_reveal(
                    self.state.objects[r.card as usize].card,
                    owner,
                    Zone::Library,
                );
            }
        }
        let private_look = (!effect.public
            && (remembers_hand || spec.remainder == LibraryRemainder::HandWithBattlefieldEntries))
            || completion.preserves_private_keep_look(spec, effect.public);
        if private_look {
            self.remember_private_library_top(owner, chooser, remaining[0]);
        } else if public_color_pairs || (remembers_hand && spec.reveal) {
            self.remember_library_top(owner, remaining[0]);
        }
        let query = self.characteristic_query();
        let mut eligible: Vec<_> = remaining
            .iter()
            .copied()
            .filter(|r| {
                within_strict_bound(self, r.card)
                    && self.library_selection_matches(spec.filter, r.card, chosen_type)
                    && match effect.look {
                        LibraryLook::UntilMatchBelowManaValue { filter, .. }
                        | LibraryLook::UntilMatchAboveManaValue { filter, .. } => {
                            self.library_selection_matches(filter, r.card, chosen_type)
                        }
                        _ => true,
                    }
                    && match spec.count {
                        LibrarySelectionCount::DistinctCardTypes(kinds) => {
                            self.current_kinds(r.card) & kinds != 0
                        }
                        LibrarySelectionCount::DistinctCreatureTypes(types) => {
                            creature_type_slot_mask(&query, r.card, types) != 0
                        }
                        LibrarySelectionCount::DistinctTwoColorPairs => {
                            color_pair_slot(query.colors(r.card)) != 0
                        }
                        _ => true,
                    }
                    && maximum_mana_value.is_none_or(|max| {
                        (completion == LibrarySelectionCompletion::MayPutLookedTopLandOrCreature
                            && self.current_kinds(r.card) & 2 != 0)
                            || u128::from(
                                self.state.objects[r.card as usize].card.fixed_mana_value(),
                            ) <= max
                    })
            })
            .collect();
        let destination = match effect.destination {
            LibraryPickDestination::BattlefieldIfManaValueAtMostElseHand(value) => {
                assert_eq!(spec.count, LibrarySelectionCount::Fixed(1));
                assert!(!spec.optional && eligible.len() <= 1);
                let maximum = self.item_amount(value, item);
                if eligible.first().is_some_and(|r| {
                    u128::from(self.state.objects[r.card as usize].card.fixed_mana_value())
                        <= maximum
                }) {
                    LibraryPickDestination::Battlefield
                } else {
                    LibraryPickDestination::Hand
                }
            }
            LibraryPickDestination::HandOrBattlefieldAtAmount { value, minimum } => {
                assert!(
                    effect.public && spec.reveal,
                    "common destination after a public reveal"
                );
                if self.item_amount(value, item) >= minimum {
                    effect.destination
                } else {
                    LibraryPickDestination::Hand
                }
            }
            destination if destination.offers_optional_entry() => {
                assert_eq!(spec.count, LibrarySelectionCount::Fixed(1));
                assert!(spec.reveal);
                destination
            }
            destination => destination,
        };
        if matches!(
            destination,
            LibraryPickDestination::Battlefield | LibraryPickDestination::BattlefieldTapped
        ) && spec.remainder == LibraryRemainder::Graveyard
        {
            eligible.retain(|object| self.can_offer_permanent_entry(object.card, owner));
        }
        let grave = || {
            self.state
                .objects
                .iter()
                .filter(|o| o.owner == owner && o.zone == Zone::Graveyard && o.is_card())
        };
        let available_colors = (spec.count == LibrarySelectionCount::ControlledColors).then(|| {
            self.state
                .objects
                .iter()
                .enumerate()
                .filter(|(_, object)| {
                    object.zone == Zone::Battlefield && object.controller == owner
                })
                .fold(0u8, |colors, (id, _)| {
                    colors | self.object_view(id as CardId).colors
                })
                & 31
        });
        let requested = match spec.count {
            LibrarySelectionCount::ControlledColors => available_colors
                .or_rollback("available colors")
                .count_ones() as usize,
            LibrarySelectionCount::DistinctCardTypes(kinds) => kinds.count_ones() as usize,
            LibrarySelectionCount::DistinctCreatureTypes(types) => {
                let masks: Vec<_> = eligible
                    .iter()
                    .map(|object| creature_type_slot_mask(&query, object.card, types))
                    .collect();
                card_type_assignment::maximum_distinct_type_count(&masks) as usize
            }
            LibrarySelectionCount::OnePerKindGroup(_) => 2,
            LibrarySelectionCount::DistinctTwoColorPairs => eligible
                .iter()
                .fold(0, |pairs, card| {
                    pairs | color_pair_slot(query.colors(card.card))
                })
                .count_ones() as usize,
            LibrarySelectionCount::DistinctNoncreatureSpellTypesThisTurn => {
                unreachable!("type mask was sampled when selection began")
            }
            LibrarySelectionCount::DistinctPower => {
                assert!(spec.optional, "distinct powers are an up-to selection");
                let query = self.characteristic_query();
                eligible
                    .iter()
                    .map(|object| query.stats(object.card).power)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
            }
            LibrarySelectionCount::Fixed(n) => usize::from(n),
            LibrarySelectionCount::ChosenX => {
                usize::try_from(item.x.unwrap_or(0)).unwrap_or(usize::MAX)
            }
            LibrarySelectionCount::ManaValueBudget { maximum_cards, .. } => {
                assert!(spec.optional, "budgeted selection requires an up-to count");
                usize::from(maximum_cards)
            }
            LibrarySelectionCount::All => eligible.len(),
            LibrarySelectionCount::RandomOne => 1,
            LibrarySelectionCount::Lessons => {
                if grave().filter(|o| o.card.has_subtype("Lesson")).count() >= 3 {
                    remaining.len()
                } else {
                    1
                }
            }
            LibrarySelectionCount::InstantAndSorcery => {
                if grave().any(|o| o.card.is_instant())
                    && grave().any(|o| o.card.kind_mask() & 4 != 0)
                {
                    2
                } else {
                    1
                }
            }
            LibrarySelectionCount::GainedLife => {
                if self.state.players[owner.index()].life_gained_this_turn > 0 {
                    2
                } else {
                    1
                }
            }
        };
        if completion == LibrarySelectionCompletion::InspectOnly {
            eligible.clear();
        }
        let maximum = requested.min(eligible.len());
        let minimum = if spec.optional
            || (spec.remainder == LibraryRemainder::OneToBottomThenExileLastToPlay
                && remaining.len() < 3)
        {
            0
        } else if matches!(spec.count, LibrarySelectionCount::DistinctCardTypes(_)) {
            maximum.min(1)
        } else {
            maximum
        };
        self.state.active_resolution_mut().selection = Some(Box::new(LibrarySelection {
            alternating: None,
            other_reveal: None,
            top_land: None,
            spec,
            owner,
            completion,
            entered: Default::default(),
            transform_pending: false,
            destination,
            exclude_selected_from_remainder: matches!(
                effect.destination,
                LibraryPickDestination::BattlefieldIfManaValueAtMostElseHand(_)
            ) || effect.destination.offers_optional_entry()
                || matches!(
                    completion,
                    LibrarySelectionCompletion::RememberEnteredCount(_)
                )
                || matches!(
                    effect.look,
                    LibraryLook::UntilKinds(_)
                        | LibraryLook::UntilKindsCount { .. }
                        | LibraryLook::UntilMatch(_)
                        | LibraryLook::UntilMatchBelowManaValue { .. }
                        | LibraryLook::UntilMatchAboveManaValue { .. }
                ),
            public: effect.public,
            entering: false,
            remaining: remaining.into(),
            eligible: eligible.into(),
            selected: Default::default(),
            bottom: Default::default(),
            minimum,
            maximum,
            ordering: false,
            random: spec.count == LibrarySelectionCount::RandomOne,
            available_colors,
        }));
        if remembers_reveal {
            let frame = self
                .state
                .active_resolution_mut()
                .selection
                .as_mut()
                .or_rollback("selection");
            if let Some(&first_match) = frame.eligible.first() {
                // UntilMatch ends the revealed prefix at its first hit.
                let final_card = frame.remaining.pop_last().or_rollback("revealed prefix");
                assert_eq!(final_card, first_match);
                frame.selected.push(first_match);
            }
            self.commit_library_selection();
            return false;
        }
        // Even a forced random remainder must expose the looked information
        // before it disappears into the library (there may be no eligible pick).
        if maximum == 0
            // A private up-to choice must also show a looked card that cannot be selected.
            && !(private_look && spec.optional)
            && !matches!(
                spec.remainder,
                LibraryRemainder::BottomRandom
                    | LibraryRemainder::Shuffle
                    | LibraryRemainder::OptionalGraveyard
                    | LibraryRemainder::OptionalBottom
            )
        {
            return self.finish_library_selection_internal();
        }
        let frame = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .selection
            .as_mut()
            .or_rollback("selection");
        // Even when every card must be picked, the player chooses their order on top.
        if minimum == frame.remaining.len()
            && (!frame.public || public_hand_pick)
            && !(frame.destination == LibraryPickDestination::Top && minimum > 1)
        {
            frame.selected = std::mem::take(&mut frame.remaining);
            return self.finish_library_selection_internal();
        }
        self.state.pending = Pending::EffectLibrarySelection { player: chooser };
        true
    }
    pub(super) fn start_optional_bottom_of_top(&mut self, item: &SpellView) -> bool {
        self.start_library_selection(
            item,
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(0),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::OptionalBottom,
                },
                look: LibraryLook::Fixed(1),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            },
        ) && self.finish_library_selection_internal()
    }

    pub(super) fn start_alternating_library_picks(&mut self, item: &SpellView, look: u16) -> bool {
        if !self.start_library_selection(
            item,
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::Keep,
                },
                look: LibraryLook::Fixed(look),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            },
        ) {
            return false;
        }
        let resolution = self.state.active_resolution_mut();
        resolution
            .selection
            .as_mut()
            .or_rollback("selection")
            .alternating = Some(AlternatingLibraryPicks {
            next: AlternatingLibraryPick::Hand,
            steps_left: look,
        });
        self.advance_alternating_library_picks()
    }

    fn advance_alternating_library_picks(&mut self) -> bool {
        loop {
            let (owner, sequence, remaining, known_top) = {
                let objects = &self.state.objects;
                let resolution = self
                    .state
                    .resolving
                    .as_mut()
                    .or_rollback("active resolution");
                let frame = resolution.selection.as_mut().or_rollback("selection");
                let owner = frame.owner;
                frame
                    .remaining
                    .retain(|&object| exact_library_card(objects, owner, object));
                frame
                    .bottom
                    .retain(|&object| exact_library_card(objects, owner, object));
                (
                    owner,
                    frame.alternating.or_rollback("alternating"),
                    frame.remaining.len(),
                    frame
                        .remaining
                        .first()
                        .or_else(|| frame.bottom.first())
                        .copied(),
                )
            };
            if let Some(top) = known_top
                && self.top_library_card(owner) == Some(top.card)
            {
                self.remember_library_top(owner, top);
            }
            match (sequence.steps_left, remaining) {
                (0, _) | (_, 0) => {
                    self.state.active_resolution_mut().selection = None;
                    return false;
                }
                (_, 1) => {
                    self.commit_alternating_library_pick(known_top.or_rollback("known top").card)
                }
                _ => {
                    self.state.pending = Pending::EffectLibrarySelection {
                        player: match sequence.next {
                            AlternatingLibraryPick::Hand => owner,
                            AlternatingLibraryPick::Bottom => owner.other(),
                        },
                    };
                    return true;
                }
            }
        }
    }

    fn commit_alternating_library_pick(&mut self, card: CardId) {
        let (owner, object, pick) = {
            let resolution = self.state.active_resolution_mut();
            let frame = resolution.selection.as_mut().or_rollback("selection");
            let index = frame
                .remaining
                .iter()
                .position(|r| r.card == card)
                .or_rollback("commit alternating library pick");
            let object = frame.remaining[index];
            let sequence = frame.alternating.as_mut().or_rollback("alternating");
            let pick = sequence.next;
            sequence.steps_left = if frame.remaining.len() == 1 {
                0
            } else {
                sequence.steps_left - 1
            };
            sequence.next = match pick {
                // The next step prunes actual departures. A prevented hand
                // move leaves the same revealed card eligible for another pick.
                AlternatingLibraryPick::Hand => AlternatingLibraryPick::Bottom,
                AlternatingLibraryPick::Bottom => {
                    frame.remaining.remove(index);
                    frame.bottom.push(object);
                    AlternatingLibraryPick::Hand
                }
            };
            (frame.owner, object, pick)
        };
        assert!(exact_library_card(&self.state.objects, owner, object));
        match pick {
            AlternatingLibraryPick::Hand => {
                let event = self.move_object(card, Zone::Hand);
                if event.moved
                    && event.destination == Zone::Hand
                    && self.object_ref(card) == event.after
                    && !self.state.known_hand.contains(&event.after)
                {
                    self.state.known_hand.push(event.after);
                }
            }
            AlternatingLibraryPick::Bottom => {
                let previous_top = self.top_library_card(owner);
                self.place_library_bottom(owner, &[object]);
                if previous_top != self.top_library_card(owner) {
                    self.forget_library_top(owner);
                }
            }
        }
    }

    fn library_selection_object_available(
        &self,
        frame: &LibrarySelection,
        object: ObjectRef,
    ) -> bool {
        if frame.completion == LibrarySelectionCompletion::MayPutLookedTopInGraveyard {
            return self.top_library_card(frame.owner) == Some(object.card)
                && self.object_ref(object.card) == object;
        }
        (frame.alternating.is_none()
            && frame.spec.count != LibrarySelectionCount::DistinctTwoColorPairs)
            || exact_library_card(&self.state.objects, frame.owner, object)
    }

    /// Batch eligibility and selected-card constraints for both the public
    /// choice view and the action visitor. Keep the original reveal order.
    pub(super) fn library_candidates<'a>(
        &'a self,
        frame: &'a LibrarySelection,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        let eligible = linear::IdSet::objects(&frame.eligible);
        let mut spent = 0u128;
        let mut powers = linear::IdSet::default();
        let mut subtype_slots = [0; u16::BITS as usize];
        let mut color_pairs = 0;
        let query = self.characteristic_query();
        match frame.spec.count {
            LibrarySelectionCount::DistinctCreatureTypes(types) => {
                for (mask, object) in subtype_slots.iter_mut().zip(&frame.selected) {
                    *mask = creature_type_slot_mask(&query, object.card, types);
                }
            }
            LibrarySelectionCount::DistinctTwoColorPairs => {
                for r in &frame.selected {
                    color_pairs |= color_pair_slot(query.colors(r.card));
                }
            }
            LibrarySelectionCount::DistinctPower => {
                for r in &frame.selected {
                    powers.insert(query.stats(r.card).power.cast_unsigned());
                }
            }
            LibrarySelectionCount::ManaValueBudget { .. } => {
                for r in &frame.selected {
                    spent +=
                        u128::from(self.state.objects[r.card as usize].card.fixed_mana_value());
                }
            }
            _ => {}
        }
        frame.remaining.iter().copied().filter(move |&object| {
            if !eligible.contains(linear::identity(Some(object)))
                || !self.library_selection_object_available(frame, object)
            {
                return false;
            }
            if let Some(colors) = frame.available_colors {
                if frame.selected.len() >= colors.count_ones() as usize {
                    return false;
                }
                let mut reachable = 1u32;
                for reference in frame.selected.iter().chain(std::iter::once(&object)) {
                    let colors = self.object_view(reference.card).colors & colors;
                    let mut next = 0u32;
                    for used in 0u8..32 {
                        if reachable & (1u32 << used) == 0 {
                            continue;
                        }
                        for bit in [1u8, 2, 4, 8, 16] {
                            if colors & bit != 0 && used & bit == 0 {
                                next |= 1u32 << (used | bit);
                            }
                        }
                    }
                    reachable = next;
                }
                if reachable == 0 {
                    return false;
                }
            }
            match frame.spec.count {
                LibrarySelectionCount::OnePerKindGroup([first, second]) => {
                    let kinds = self.current_kinds(object.card);
                    match frame.selected.as_slice() {
                        [] => kinds & (first | second) != 0,
                        [previous] => {
                            let earlier = self.current_kinds(previous.card);
                            earlier & first != 0 && kinds & second != 0
                                || earlier & second != 0 && kinds & first != 0
                        }
                        _ => false,
                    }
                }
                LibrarySelectionCount::DistinctCardTypes(kinds) => {
                    if frame.selected.len() >= kinds.count_ones() as usize {
                        return false;
                    }
                    let masks: Vec<_> = frame
                        .selected
                        .iter()
                        .chain(std::iter::once(&object))
                        .map(|reference| self.current_kinds(reference.card) & kinds)
                        .collect();
                    card_type_assignment::distinct_type_assignment(&masks)
                }
                LibrarySelectionCount::DistinctCreatureTypes(types) => {
                    let selected = frame.selected.len();
                    if selected >= types.len() {
                        return false;
                    }
                    let mut masks = subtype_slots;
                    masks[selected] = creature_type_slot_mask(&query, object.card, types);
                    card_type_assignment::distinct_type_assignment(&masks[..=selected])
                }
                LibrarySelectionCount::DistinctTwoColorPairs => {
                    let pair = color_pair_slot(query.colors(object.card));
                    (pair & !color_pairs) != 0
                }
                LibrarySelectionCount::DistinctPower => {
                    !powers.contains(query.stats(object.card).power.cast_unsigned())
                }
                LibrarySelectionCount::ManaValueBudget { maximum_total, .. } => {
                    spent
                        + u128::from(
                            self.state.objects[object.card as usize]
                                .card
                                .fixed_mana_value(),
                        )
                        <= u128::from(maximum_total)
                }
                _ => true,
            }
        })
    }
    pub(super) fn choose_library_selection(&mut self, card: CardId) {
        let f = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .selection
            .as_mut()
            .or_rollback("selection");
        if f.alternating.is_some() {
            self.commit_alternating_library_pick(card);
            if !self.advance_alternating_library_picks() {
                self.run_program();
            }
            return;
        }
        let index = f
            .remaining
            .iter()
            .position(|r| r.card == card)
            .or_rollback("choose library selection");
        f.selected.push(f.remaining.remove(index));
    }
    pub(super) fn order_library_bottom(&mut self, card: CardId) {
        let f = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .selection
            .as_mut()
            .or_rollback("selection");
        let index = f
            .remaining
            .iter()
            .position(|r| r.card == card)
            .or_rollback("order library bottom");
        f.bottom.push(f.remaining.remove(index));
        if f.remaining.is_empty() {
            self.commit_library_selection();
            self.run_program();
        }
    }
    pub(super) fn finish_library_selection(&mut self) {
        let count = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .selection
            .as_ref()
            .or_rollback("selection");
        let count = if count.random {
            count.eligible.len()
        } else {
            0
        };
        if count > 0 {
            let index = self.state.rng.below(count as u64) as usize;
            let card = self
                .state
                .resolving
                .as_ref()
                .or_rollback("active resolution")
                .selection
                .as_ref()
                .or_rollback("selection")
                .eligible[index]
                .card;
            self.choose_library_selection(card);
        }
        if !self.finish_library_selection_internal() {
            self.run_program();
        }
    }
    fn finish_library_selection_internal(&mut self) -> bool {
        let resolution = self.state.active_resolution_mut();
        let chooser = resolution.item.controller;
        let f = resolution.selection.as_mut().or_rollback("selection");
        if f.completion == LibrarySelectionCompletion::RevealHandsInTurnOrder {
            return self.finish_each_library_hand_reveal();
        }
        if f.spec.remainder == LibraryRemainder::OneToGraveyardThenLastToBottom
            && f.destination == LibraryPickDestination::Hand
        {
            return self.continue_library_graveyard_then_bottom(chooser);
        }
        if f.spec.remainder == LibraryRemainder::OneToBottomThenExileLastToPlay {
            return self.continue_hand_bottom_exile(chooser);
        }
        if f.top_land == Some(TopLandStage::HandThenLands) {
            let owner = f.owner;
            self.continue_top_hand_then_lands(owner);
            return true;
        }
        if f.top_land == Some(TopLandStage::BattlefieldOrHand) {
            if f.selected.is_empty() {
                f.selected.append(&mut f.remaining);
                f.destination = LibraryPickDestination::Hand;
            } else {
                f.completion = LibrarySelectionCompletion::TopLandFallbackToHand;
            }
        }
        if f.top_land == Some(TopLandStage::Hand) && f.selected.is_empty() {
            f.top_land = Some(TopLandStage::Graveyard);
            f.destination = LibraryPickDestination::Graveyard;
            f.spec.reveal = false;
            f.eligible.clone_from(&f.remaining);
            self.state.pending = Pending::EffectLibrarySelection { player: chooser };
            return true;
        }
        if f.destination.offers_common_destination() {
            if !f.selected.is_empty() {
                self.state.pending = Pending::EffectOptional {
                    player: chooser,
                    skip_to: resolution.pc,
                };
                return true;
            }
            f.destination = LibraryPickDestination::Hand;
        }
        if f.destination.offers_optional_entry() {
            if let Some(&selected) = f.selected.first() {
                let owner = f.owner;
                let destination = f.destination;
                let pc = resolution.pc;
                let card = self.state.objects[selected.card as usize].card;
                self.record_zone_reveal(card, owner, Zone::Library);
                if self.top_library_card(owner) == Some(selected.card) {
                    self.remember_library_top(owner, selected);
                }
                let may_enter = match destination {
                    LibraryPickDestination::MayEnterBattlefieldOnOwnTurn => {
                        self.state.active == chooser
                    }
                    LibraryPickDestination::MayEnterBattlefield {
                        maximum_mana_value, ..
                    } => card.fixed_mana_value() <= maximum_mana_value,
                    _ => unreachable!("validated optional library destination"),
                };
                if may_enter {
                    self.state.pending = Pending::EffectOptional {
                        player: chooser,
                        skip_to: pc,
                    };
                    return true;
                }
            }
            self.state
                .active_resolution_mut()
                .selection
                .as_mut()
                .or_rollback("selection")
                .destination = LibraryPickDestination::Hand;
        }
        let f = self
            .state
            .active_resolution()
            .selection
            .as_ref()
            .or_rollback("selection");
        if f.destination == LibraryPickDestination::Top && f.spec.reveal && !f.public && !f.ordering
        {
            let owner = f.owner;
            // Ordering the chosen and unchosen library cards is private (CR 401.4).
            // Reveal the chosen identities without publishing their selection order.
            let mut revealed = f
                .selected
                .iter()
                .map(|object| self.state.objects[object.card as usize].card)
                .collect::<Vec<_>>();
            revealed.sort_unstable();
            for card in revealed {
                self.record_zone_reveal(card, owner, Zone::Library);
            }
        }
        let f = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .selection
            .as_mut()
            .or_rollback("selection");
        if let LibraryPickDestination::ExileFaceDownCastByKind(kinds) = f.destination
            && !f.ordering
        {
            let selected = std::mem::take(&mut f.selected);
            let owner = f.owner;
            let cards = selected
                .iter()
                .filter(|&&card| exact_library_card(&self.state.objects, owner, card))
                .map(|card| card.card)
                .collect::<Vec<_>>();
            let events = self.move_objects_raw(&cards, Zone::Exile);
            for event in &events {
                if event.moved && event.destination == Zone::Exile {
                    self.grant_face_down_exile_cast_by_kind(chooser, event.after, kinds);
                }
            }
            self.finish_zone_events(&events, &[]);
        }
        let f = self
            .state
            .active_resolution_mut()
            .selection
            .as_mut()
            .or_rollback("selection");
        if f.destination == LibraryPickDestination::Manifest && !f.ordering {
            // The manifest must finish, including any entry replacements, before
            // deciding where to put the other looked-at card.
            self.commit_library_selection();
            return false;
        }
        if matches!(
            f.spec.remainder,
            LibraryRemainder::OptionalGraveyard | LibraryRemainder::OptionalBottom
        ) && !f.remaining.is_empty()
            && !f.ordering
        {
            f.ordering = true;
            self.state.pending = Pending::EffectLibrarySelection { player: chooser };
            return true;
        }
        if f.spec.remainder == LibraryRemainder::BottomAny && !f.remaining.is_empty() {
            f.ordering = true;
            self.state.pending = Pending::EffectLibrarySelection { player: chooser };
            true
        } else {
            self.commit_library_selection();
            false
        }
    }
    pub(super) fn complete_optional_library_destination(&mut self, accept: bool) -> bool {
        let Some(frame) = self
            .state
            .resolving
            .as_mut()
            .and_then(|resolution| resolution.selection.as_mut())
            .filter(|frame| {
                frame.destination.offers_optional_entry()
                    || frame.destination.offers_common_destination()
            })
        else {
            return false;
        };
        if frame.destination.offers_common_destination() {
            frame.destination = if accept {
                LibraryPickDestination::Battlefield
            } else {
                LibraryPickDestination::Hand
            };
        } else if accept {
            let (keywords, follow_public_redirect) = match frame.destination {
                LibraryPickDestination::MayEnterBattlefieldOnOwnTurn => (Keywords::NONE, false),
                LibraryPickDestination::MayEnterBattlefield { keywords, .. } => (keywords, true),
                _ => unreachable!("validated optional library destination"),
            };
            frame.destination = LibraryPickDestination::Battlefield;
            frame.completion = LibrarySelectionCompletion::BattlefieldFallbackToHand {
                keywords,
                follow_public_redirect,
            };
        } else {
            frame.destination = LibraryPickDestination::Hand;
        }
        if !self.finish_library_selection_internal() {
            self.run_program();
        }
        true
    }
    fn continue_library_graveyard_then_bottom(&mut self, chooser: Player) -> bool {
        let mut frame = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .selection
            .take()
            .or_rollback("selection");
        self.library_selected_to_hand(&frame);
        frame
            .remaining
            .retain(|&card| exact_library_card(&self.state.objects, frame.owner, card));
        if frame.remaining.is_empty() {
            return false;
        }

        frame.selected.clear();
        frame.destination = LibraryPickDestination::Graveyard;
        frame.eligible.clone_from(&frame.remaining);
        frame.minimum = 1;
        frame.maximum = 1;
        let forced = frame.remaining.len() == 1;
        if forced {
            frame.selected.append(&mut frame.remaining);
        }
        self.state.active_resolution_mut().selection = Some(frame);
        if forced {
            self.commit_library_selection();
            false
        } else {
            self.state.pending = Pending::EffectLibrarySelection { player: chooser };
            true
        }
    }

    fn continue_hand_bottom_exile(&mut self, chooser: Player) -> bool {
        let mut frame = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .selection
            .take()
            .or_rollback("selection");
        frame
            .remaining
            .retain(|&card| exact_library_card(&self.state.objects, frame.owner, card));
        match frame.destination {
            LibraryPickDestination::Hand => {
                self.library_selected_to_hand(&frame);
                frame
                    .remaining
                    .retain(|&card| exact_library_card(&self.state.objects, frame.owner, card));
                if frame.remaining.is_empty() {
                    return false;
                }
                frame.selected.clear();
                frame.destination = LibraryPickDestination::Bottom;
                frame.eligible.clone_from(&frame.remaining);
                // With two cards left, both available destinations must receive a card.
                frame.minimum = usize::from(frame.remaining.len() == 2);
                self.state.active_resolution_mut().selection = Some(frame);
                self.state.pending = Pending::EffectLibrarySelection { player: chooser };
                true
            }
            LibraryPickDestination::Bottom => {
                self.bottom_selected_library_cards(frame.owner, &frame.selected);
                debug_assert!(frame.remaining.len() <= 1);
                frame.selected = std::mem::take(&mut frame.remaining);
                frame.destination = LibraryPickDestination::ExilePlayThisTurn;
                frame.spec.remainder = LibraryRemainder::Keep;
                self.state.active_resolution_mut().selection = Some(frame);
                self.commit_library_selection();
                false
            }
            _ => unreachable!("hand/bottom/exile continuation requires the first or second stage"),
        }
    }

    fn bottom_selected_library_cards(&mut self, owner: Player, cards: &[ObjectRef]) {
        let previous = self.top_library_card(owner);
        self.place_library_bottom(owner, cards);
        if self.top_library_card(owner) != previous {
            self.forget_library_top(owner);
            self.library_top_changed(owner);
        }
    }

    fn continue_top_hand_then_lands(&mut self, owner: Player) {
        let mut frame = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .selection
            .take()
            .or_rollback("selection");
        if let Some(chosen) = frame.selected.pop() {
            assert_eq!(self.object_ref(chosen.card), chosen);
            assert_eq!(self.state.objects[chosen.card as usize].zone, Zone::Library);
            let events = self.move_objects_raw(&[chosen.card], Zone::Hand);
            self.finish_zone_events(&events, &[]);
        }
        // The first stage's candidate list is the entire original looked set.
        // A prevented hand move leaves that exact card eligible for this stage.
        frame.remaining = std::mem::take(&mut frame.eligible);
        frame.remaining.retain(|&card| {
            self.object_ref(card.card) == card
                && self.state.objects[card.card as usize].zone == Zone::Library
        });
        frame.eligible = frame
            .remaining
            .iter()
            .copied()
            .filter(|card| self.state.objects[card.card as usize].card.is_land())
            .collect();
        frame.top_land = None;
        frame.destination = LibraryPickDestination::BattlefieldTapped;
        frame.spec.filter = LibrarySelectionFilter::Kinds(2);
        frame.spec.count = LibrarySelectionCount::All;
        frame.spec.remainder = LibraryRemainder::Graveyard;
        frame.maximum = frame.eligible.len();
        self.state.active_resolution_mut().selection = Some(frame);
        // Keep the same private choice boundary even when no looked land qualifies.
        self.state.pending = Pending::EffectLibrarySelection { player: owner };
    }
    fn witnessed_pick_with_one_library_card_left(
        &self,
        selection: &LibrarySelection,
    ) -> Option<(ObjectRef, ObjectRef)> {
        let [chosen] = selection.selected.as_slice() else {
            return None;
        };
        let remaining = match (selection.remaining.as_slice(), selection.bottom.as_slice()) {
            ([remaining], []) | ([], [remaining]) => *remaining,
            _ => return None,
        };
        if self.library_card_position(selection.owner, 2).is_some() {
            return None;
        }
        let witnesses = self.library_top_witnesses(selection.owner);
        (witnesses.public == Some(*chosen) || witnesses.opponent == Some(*chosen))
            .then_some((*chosen, remaining))
    }

    fn commit_library_selection(&mut self) {
        let mut f = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .selection
            .take()
            .or_rollback("selection");
        let owner = f.owner;
        if f.completion == LibrarySelectionCompletion::InspectOnly {
            return;
        }
        if f.completion == LibrarySelectionCompletion::MayPutLookedTopInGraveyard {
            if let Some(&top) = f.selected.first()
                && self.library_selection_object_available(&f, top)
            {
                self.move_object(top.card, Zone::Graveyard);
            }
            return;
        }
        let chooser = self.state.active_resolution().item.controller;
        let remembers_hand = f.completion.tracks_hand_selection();
        let private_top_pick = !f.public && f.destination == LibraryPickDestination::Top;
        let revealed_top_pick = f.spec.reveal && f.selected.len() == 1;
        let preserves_looked_top = private_top_pick
            && ((f.selected.is_empty() && f.spec.remainder == LibraryRemainder::Keep)
                || self.library_card_count(owner) == 1);
        let privately_known_top = match (private_top_pick, f.selected.first()) {
            (true, Some(&top)) => Some(top),
            (true, None) if preserves_looked_top => {
                f.remaining.first().or(f.bottom.first()).copied()
            }
            _ => None,
        };
        // A deterministic hand move carries an existing top witness into the hand.
        // Other private selections can hide which of several looked cards moved.
        let simultaneous_entries = f.spec.remainder == LibraryRemainder::HandWithBattlefieldEntries;
        let all_looked_to_hand = (f.spec.remainder == LibraryRemainder::Hand
            || simultaneous_entries)
            && (f.selected.is_empty() || f.destination == LibraryPickDestination::Hand);
        let all_looked_cards_selected_for_hand = f.destination == LibraryPickDestination::Hand
            && !f.selected.is_empty()
            && f.remaining.is_empty()
            && f.bottom.is_empty();
        let private_hand_pick = !f.public
            && !f.spec.reveal
            && !all_looked_to_hand
            && !all_looked_cards_selected_for_hand;
        let witnessed_pick = if private_hand_pick && f.destination == LibraryPickDestination::Hand {
            self.witnessed_pick_with_one_library_card_left(&f)
        } else {
            None
        };
        let preserve_top = simultaneous_entries
            || all_looked_to_hand
            || all_looked_cards_selected_for_hand
            || f.top_land == Some(TopLandStage::BattlefieldOrHand)
            || f.completion.preserves_private_keep_look(f.spec, f.public)
            || preserves_looked_top
            || (f.spec.remainder == LibraryRemainder::OptionalBottom
                && f.selected.is_empty()
                && (f.bottom.is_empty() || self.state.players[owner.index()].library.len() == 1))
            || (remembers_hand
                && f.selected.is_empty()
                && f.spec.remainder == LibraryRemainder::Keep);
        if !preserve_top && (f.top_land.is_none() || !f.selected.is_empty()) {
            self.forget_library_top(owner);
        }
        for reference in f.selected.iter().chain(&f.remaining).chain(&f.bottom) {
            assert_eq!(self.object_ref(reference.card), *reference);
            assert_eq!(
                self.state.objects[reference.card as usize].zone,
                Zone::Library
            );
        }
        if simultaneous_entries {
            // Split the original choices before any replacement or attachment decisions.
            // An Aura that cannot attach stays in the library instead of joining the hand.
            assert_eq!(f.destination, LibraryPickDestination::Battlefield);
            let moves = f
                .selected
                .iter()
                .map(|r| self.entry_move(r.card, Zone::Battlefield, false))
                .chain(
                    f.remaining
                        .iter()
                        .map(|r| self.entry_move(r.card, Zone::Hand, false)),
                )
                .collect();
            self.stage_entries(moves, None);
            return;
        }
        if f.destination == LibraryPickDestination::Manifest && f.ordering {
            // If the chosen card was prevented from entering, the other card
            // can still be placed on top, above the prevented card.
            if let Some(&top) = f.remaining.first() {
                self.forget_library_top(owner);
                let library = &mut self.state.players[owner.index()].library;
                library.retain(|id| !f.remaining.iter().any(|object| object.card == *id));
                library.extend(f.remaining.iter().rev().map(|object| object.card));
                self.remember_private_library_top(owner, chooser, top);
            }
            self.commit_library_remainder(owner, *f);
            return;
        }
        if matches!(
            f.destination,
            LibraryPickDestination::Cloak | LibraryPickDestination::Manifest
        ) {
            f.selected.reverse();
            self.advance_library_face_down(f);
            return;
        }
        if f.destination == LibraryPickDestination::LandsTappedRestHand {
            // The unchosen cards move first. During any ensuing entry choices,
            // only the selected, revealed cards remain in the public frame.
            self.commit_library_remainder(owner, (*f).clone());
            f.remaining.clear();
            f.bottom.clear();
            f.public = true;
            let moves: Vec<_> = f
                .selected
                .iter()
                .filter(|r| self.state.objects[r.card as usize].card.is_land())
                .map(|r| {
                    let mut movement = self.entry_move(r.card, Zone::Battlefield, true);
                    movement.controller = owner;
                    movement
                })
                .collect();
            if moves.is_empty() {
                self.library_selected_to_hand(&f);
            } else {
                f.entering = true;
                self.state.active_resolution_mut().selection = Some(f);
                self.stage_entries(moves, None);
            }
            return;
        }
        let ids: Vec<_> = f.selected.iter().map(|r| r.card).collect();
        if remembers_hand
            && f.spec.reveal
            && !(f.public && f.spec.count == LibrarySelectionCount::DistinctTwoColorPairs)
        {
            let revealed = if f.public {
                let cohort: std::collections::HashSet<_> = f
                    .remaining
                    .iter()
                    .chain(&f.selected)
                    .chain(&f.bottom)
                    .copied()
                    .collect();
                self.state.players[owner.index()]
                    .library
                    .iter()
                    .rev()
                    .map(|&card| self.object_ref(card))
                    .filter(|object| cohort.contains(object))
                    .collect::<Vec<_>>()
            } else {
                f.selected.to_vec()
            };
            for reference in revealed {
                let card = self.state.objects[reference.card as usize].card;
                self.record_zone_reveal(card, owner, Zone::Library);
                if self.top_library_card(owner) == Some(reference.card) {
                    self.remember_library_top(owner, reference);
                }
            }
        }
        let events = match f.destination {
            LibraryPickDestination::Hand if private_hand_pick => {
                self.move_private_library_picks_to_hand(&ids)
            }
            LibraryPickDestination::Hand => self.move_objects_raw(&ids, Zone::Hand),
            LibraryPickDestination::Graveyard => self.move_objects_raw(&ids, Zone::Graveyard),
            LibraryPickDestination::Exile
            | LibraryPickDestination::ExilePlotted
            | LibraryPickDestination::ExileCastThisTurn
            | LibraryPickDestination::ExilePlayThisTurn
            | LibraryPickDestination::ExileCastFreeThisTurn
            | LibraryPickDestination::ExileFaceDownRemember { .. }
            | LibraryPickDestination::ExileFaceDownPlay { .. }
            | LibraryPickDestination::ExileFaceDownCast { .. } => {
                self.move_objects_raw(&ids, Zone::Exile)
            }
            _ => Vec::new(),
        };
        if remembers_hand {
            let count = events
                .iter()
                .filter(|event| event.moved && event.destination == Zone::Hand)
                .count();
            self.state.active_resolution_mut().moved_count =
                Some(u64::try_from(count).capacity("selected hand count exhausted"));
        }
        if matches!(
            f.destination,
            LibraryPickDestination::ExileCastThisTurn | LibraryPickDestination::ExilePlayThisTurn
        ) {
            for event in &events {
                if event.moved && event.destination == Zone::Exile {
                    self.grant_exile_play_permission(owner, event.after, false);
                    if f.destination == LibraryPickDestination::ExileCastThisTurn {
                        self.state
                            .exile_permissions
                            .iter_mut()
                            .find(|p| p.object == event.after && p.player == owner && !p.cast_only)
                            .or_rollback("commit library selection")
                            .cast_only = true;
                    }
                }
            }
        }
        if f.destination == LibraryPickDestination::ExileCastFreeThisTurn {
            for event in &events {
                if event.moved && event.destination == Zone::Exile {
                    self.grant_exile_free_permission_until_end(chooser, event.after);
                }
            }
        }
        if let LibraryPickDestination::ExileFaceDownRemember { counter } = f.destination {
            let mut exiled = Vec::new();
            for event in &events {
                if event.moved && event.destination == Zone::Exile {
                    for card in event.objects_after() {
                        self.remember_face_down_exile(card, 1 << chooser.index(), None);
                        if let Some(kind) = counter {
                            self.add_counter(card.card, kind, 1);
                        }
                        exiled.push(card);
                    }
                }
            }
            self.group_face_down_exiles(exiled.iter().copied());
            self.state.active_resolution_mut().remembered_objects =
                (!exiled.is_empty()).then(|| exiled.into());
        }
        if let LibraryPickDestination::ExileFaceDownPlay { spend_any_mana }
        | LibraryPickDestination::ExileFaceDownCast { spend_any_mana } = f.destination
        {
            let cast_only = matches!(
                f.destination,
                LibraryPickDestination::ExileFaceDownCast { .. }
            );
            for event in &events {
                if event.moved && event.destination == Zone::Exile {
                    self.grant_face_down_exile_permission(
                        event.after,
                        &[chooser],
                        spend_any_mana,
                        cast_only,
                    );
                }
            }
            self.group_face_down_exile_arrivals(&events);
        }
        if f.destination == LibraryPickDestination::Hideaway {
            let events = self.move_objects_raw(&ids, Zone::Exile);
            let item = &self.state.active_resolution().item;
            let source = item.source.or_rollback("hideaway has source").object;
            let origin = item.source_ability_origin;
            for event in &events {
                if event.moved && event.destination == Zone::Exile {
                    self.link_exile_to_ability(source, origin, event.after);
                    self.remember_face_down_exile(event.after, 1 << owner.index(), Some(source));
                }
            }
            self.finish_zone_events(&events, &[]);
        }
        if f.spec.reveal {
            for e in &events {
                if e.moved
                    && e.destination == Zone::Hand
                    && !self.state.known_hand.contains(&e.after)
                {
                    self.state.known_hand.push(e.after);
                }
            }
        }
        self.finish_zone_events(&events, &[]);
        if let LibrarySelectionCompletion::GainLifeForLegendary(life) = f.completion
            && events.iter().any(|event| event.before.is_legendary())
        {
            self.gain_life(chooser, i128::from(life));
        }
        if f.destination == LibraryPickDestination::ExilePlotted {
            for event in &events {
                self.commit_plotted_move(event);
            }
        }
        if f.destination == LibraryPickDestination::Bottom {
            self.bottom_selected_library_cards(owner, &f.selected);
        }
        if f.destination == LibraryPickDestination::Top {
            let library = &mut self.state.players[owner.index()].library;
            library.retain(|id| !ids.contains(id));
            library.extend(ids.iter().rev());
        }
        if matches!(
            f.destination,
            LibraryPickDestination::Battlefield
                | LibraryPickDestination::BattlefieldWithCounters(_)
                | LibraryPickDestination::BattlefieldWithCountersAtMost { .. }
                | LibraryPickDestination::BattlefieldTapped
                | LibraryPickDestination::BattlefieldTappedAttacking
        ) && !ids.is_empty()
        {
            f.entering = true;
            let attacking = f.destination == LibraryPickDestination::BattlefieldTappedAttacking;
            let tapped = attacking || f.destination == LibraryPickDestination::BattlefieldTapped;
            let (counters, counter_ceiling) = match f.destination {
                LibraryPickDestination::BattlefieldWithCounters(counters) => (counters, None),
                LibraryPickDestination::BattlefieldWithCountersAtMost {
                    maximum_mana_value,
                    counters,
                } => (counters, Some(maximum_mana_value)),
                _ => (&[][..], None),
            };
            let resolution = self.state.active_resolution_mut();
            let public_origin = f.public && f.top_land == Some(TopLandStage::BattlefieldOrHand)
                || matches!(
                    f.completion,
                    LibrarySelectionCompletion::BattlefieldFallbackToHand { .. }
                        | LibrarySelectionCompletion::RememberRevealedCount
                );
            let keywords_after = match f.completion {
                LibrarySelectionCompletion::BattlefieldFallbackToHand { keywords, .. }
                    if keywords != Keywords::NONE =>
                {
                    let source = resolution
                        .item
                        .source
                        .or_rollback("library entry grant source");
                    Some((source.object, keywords))
                }
                _ => None,
            };
            resolution.selection = Some(f);
            let moves = ids
                .into_iter()
                .map(|id| {
                    let mut movement = self.entry_move(id, Zone::Battlefield, tapped);
                    movement.choose_attacking_defender = attacking;
                    movement.controller = owner;
                    movement.keywords_after = keywords_after;
                    if counter_ceiling.is_none_or(|maximum| self.object_mana_value(id) <= maximum) {
                        movement.effect_counters = counters;
                    }
                    movement.public_origin = public_origin;
                    movement.reveal_hand = public_origin;
                    movement
                })
                .collect();
            self.stage_entries(moves, None);
            return;
        }
        if matches!(
            f.completion,
            LibrarySelectionCompletion::RememberExile
                | LibrarySelectionCompletion::OpponentRememberExile
        ) {
            self.state.active_resolution_mut().milled = events
                .iter()
                .filter(|event| event.moved && event.destination == Zone::Exile)
                .map(|event| event.after)
                .collect();
        }
        self.commit_library_remainder(owner, *f);
        // A fresh public singleton can identify the original witnessed top's move
        // only when the two visible faces are distinguishable.
        if let Some((chosen, remaining)) = witnessed_pick
            && self.library_card_position(owner, 1).is_none()
            && self.continuously_revealed_library_top(owner) == Some(remaining)
            && let Some(event) = events.iter().find(|event| {
                event.before.reference == chosen
                    && event.before.card.front_face().identity()
                        != self.state.objects[remaining.card as usize]
                            .card
                            .front_face()
                            .identity()
                    && event.moved
                    && event.destination == Zone::Hand
                    && self.object_ref(event.after.card) == event.after
                    && self.state.objects[event.after.card as usize].zone == Zone::Hand
            })
            && !self.state.known_hand.contains(&event.after)
        {
            self.state.known_hand.push(event.after);
        }
        if let Some(top) = privately_known_top
            && self.top_library_card(owner) == Some(top.card)
            && self.object_ref(top.card) == top
        {
            if revealed_top_pick {
                self.remember_library_top(owner, top);
            } else {
                self.remember_private_library_top(owner, chooser, top);
            }
        }
    }
    fn library_selected_to_hand(&mut self, frame: &LibrarySelection) {
        let nonlands_only = frame.destination == LibraryPickDestination::LandsTappedRestHand;
        let follow_redirect = frame.completion.follows_public_entry_redirect();
        let ids: Vec<_> = frame
            .selected
            .iter()
            .filter(|r| {
                (exact_library_card(&self.state.objects, frame.owner, **r)
                    || follow_redirect && self.public_library_entry_redirect(**r))
                    && (!nonlands_only || !self.state.objects[r.card as usize].card.is_land())
            })
            .map(|r| r.card)
            .collect();
        let events = self.move_objects_raw(&ids, Zone::Hand);
        if frame.spec.reveal || follow_redirect {
            self.state.known_hand.extend(
                events
                    .iter()
                    .filter(|e| {
                        e.moved
                            && e.destination == Zone::Hand
                            && (frame.spec.reveal || e.before.zone != Zone::Library)
                    })
                    .map(|e| e.after),
            );
        }
        self.finish_zone_events(&events, &[]);
    }
    pub(super) fn public_library_entry_redirect(&self, object: ObjectRef) -> bool {
        let card = &self.state.objects[object.card as usize];
        self.object_ref(object.card) == object
            && matches!(card.zone, Zone::Exile | Zone::Graveyard | Zone::Command)
            && !self.exiled_face_down(object)
    }
    fn commit_library_remainder(&mut self, owner: Player, mut f: LibrarySelection) {
        // Entry replacements may move another looked card. The remainder means
        // the original looked incarnations actually still in this library.
        let remains = |r: &ObjectRef| {
            self.object_ref(r.card) == *r
                && self.state.objects[r.card as usize].zone == Zone::Library
                && self.state.objects[r.card as usize].owner == owner
        };
        f.remaining.retain(remains);
        f.bottom.retain(remains);
        if !f.random
            && !f.exclude_selected_from_remainder
            && (matches!(
                f.destination,
                LibraryPickDestination::Battlefield
                    | LibraryPickDestination::BattlefieldWithCounters(_)
                    | LibraryPickDestination::BattlefieldWithCountersAtMost { .. }
                    | LibraryPickDestination::BattlefieldTapped
                    | LibraryPickDestination::BattlefieldTappedAttacking
            ) || f.completion == LibrarySelectionCompletion::RememberExile)
        {
            f.remaining.extend(f.selected.iter().copied().filter(|r| {
                self.object_ref(r.card) == *r
                    && self.state.objects[r.card as usize].zone == Zone::Library
            }));
        }
        match f.spec.remainder {
            LibraryRemainder::OneToBottomThenExileLastToPlay => {
                unreachable!("handled by staged choices")
            }
            LibraryRemainder::OneToGraveyardThenLastToBottom => {
                if !f.remaining.is_empty() {
                    self.place_library_bottom(owner, &f.remaining);
                }
            }
            LibraryRemainder::OptionalGraveyard => {
                let ids: Vec<_> = f.bottom.iter().map(|r| r.card).collect();
                let events = self.move_objects_raw(&ids, Zone::Graveyard);
                self.finish_zone_events(&events, &[]);
            }
            LibraryRemainder::ExileWithCounter(kind) => {
                let ids: Vec<_> = f.remaining.iter().map(|object| object.card).collect();
                let events = self.move_objects_raw(&ids, Zone::Exile);
                for event in events.iter().filter(|event| {
                    event.moved && event.destination == Zone::Exile && event.was_card
                }) {
                    self.add_counter(event.after.card, kind, 1);
                }
                self.finish_zone_events(&events, &[]);
            }
            LibraryRemainder::Keep => (),
            LibraryRemainder::Shuffle => {
                self.shuffle_library_cards(owner);
            }
            LibraryRemainder::Graveyard => {
                let ids: Vec<_> = f.remaining.iter().map(|r| r.card).collect();
                let events = self.move_objects_raw(&ids, Zone::Graveyard);
                self.finish_zone_events(&events, &[]);
            }
            LibraryRemainder::HandWithBattlefieldEntries => {
                unreachable!("hand moves are part of the entry batch")
            }
            LibraryRemainder::Hand => {
                let ids: Vec<_> = f.remaining.iter().map(|r| r.card).collect();
                let events = self.move_objects_raw(&ids, Zone::Hand);
                if f.public {
                    for event in &events {
                        if event.moved
                            && event.destination == Zone::Hand
                            && !self.state.known_hand.contains(&event.after)
                        {
                            self.state.known_hand.push(event.after);
                        }
                    }
                }
                self.finish_zone_events(&events, &[]);
            }
            LibraryRemainder::BottomAny
            | LibraryRemainder::BottomRandom
            | LibraryRemainder::OptionalBottom => {
                if f.spec.remainder == LibraryRemainder::BottomRandom {
                    f.bottom = std::mem::take(&mut f.remaining);
                    self.state.rng.shuffle(&mut f.bottom);
                }
                self.bottom_library_remainder(owner, &f.bottom);
                if f.public && f.spec.count == LibrarySelectionCount::DistinctTwoColorPairs {
                    self.remember_revealed_library_singleton(owner, &f.bottom);
                }
            }
        }
    }
    pub(super) fn bottom_library_remainder(&mut self, owner: Player, order: &[ObjectRef]) {
        if order.is_empty() {
            return;
        }
        // A known top entering a hidden order stops being known before it
        // moves. Whether it happens to land back on top cannot leak the order.
        let library = &self.state.players[owner.index()].library;
        let mut cards = legality_work::rows(library)
            .iter()
            .rev()
            .copied()
            .filter(|&id| self.state.objects[id as usize].is_card());
        if cards.next().is_some_and(|top| {
            legality_work::rows(order)
                .iter()
                .any(|object| object.card == top)
        }) && cards.next().is_some()
        {
            self.forget_library_top(owner);
        }
        self.place_library_bottom(owner, order);
    }

    pub(super) fn place_library_bottom(&mut self, owner: Player, order: &[ObjectRef]) {
        let mut selected = linear::IdSet::default();
        for object in order {
            selected.insert(u128::from(object.card));
        }
        let library = &mut self.state.players[owner.index()].library;
        legality_work::relation_reads(order.len() + library.len());
        library.retain(|id| !selected.contains(u128::from(*id)));
        library.splice(0..0, order.iter().rev().map(|r| r.card));
    }
    pub(super) fn capture_selected_library_entry(&mut self, events: &[ZoneChange]) {
        let Some(frame) = self
            .state
            .resolving
            .as_ref()
            .and_then(|r| r.selection.as_ref())
            .filter(|frame| {
                frame.entering
                    && (frame.completion.follows_public_entry_redirect()
                        || matches!(
                            frame.completion,
                            LibrarySelectionCompletion::MayTransform
                                | LibrarySelectionCompletion::ReflexiveEntry { .. }
                                | LibrarySelectionCompletion::SacrificeEnteredAtNextOwnEndStep
                                | LibrarySelectionCompletion::RememberEnteredCount(_)
                        ))
            })
        else {
            return;
        };
        if frame.completion.follows_public_entry_redirect() {
            let Some(&selected) = frame.selected.first() else {
                return;
            };
            // CR 400.7j: follow a replacement's actual result only in a public zone.
            if let Some(redirected) = events.iter().find_map(|event| {
                (event.moved
                    && event.before.reference == selected
                    && self.public_library_entry_redirect(event.after))
                .then_some(event.after)
            }) {
                self.state
                    .active_resolution_mut()
                    .selection
                    .as_mut()
                    .or_rollback("selection")
                    .selected[0] = redirected;
            }
            return;
        }
        let entered: Vec<_> = events
            .iter()
            .filter(|event| {
                event.moved
                    && event.destination == Zone::Battlefield
                    && frame.selected.contains(&event.before.reference)
            })
            .map(|event| event.after)
            .filter(|object| match frame.completion {
                LibrarySelectionCompletion::MayTransform
                | LibrarySelectionCompletion::SacrificeEnteredAtNextOwnEndStep => true,
                LibrarySelectionCompletion::RememberEnteredCount(kinds) => {
                    kinds == 0 || self.current_kinds(object.card) & kinds != 0
                }
                LibrarySelectionCompletion::ReflexiveEntry { kinds, subtype, .. } => {
                    (kinds == 0 || self.current_kinds(object.card) & kinds != 0)
                        && subtype.is_none_or(|subtype| self.has_subtype(object.card, subtype))
                }
                _ => false,
            })
            .collect();
        self.state
            .active_resolution_mut()
            .selection
            .as_mut()
            .or_rollback("selection")
            .entered
            .extend(entered);
    }
    pub(super) fn complete_library_entry_transform(&mut self, accept: bool) -> bool {
        if !self
            .state
            .resolving
            .as_ref()
            .and_then(|r| r.selection.as_ref())
            .is_some_and(|frame| frame.transform_pending)
        {
            return false;
        }
        let frame = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .selection
            .take()
            .or_rollback("selection");
        if accept && let Some(&recipient) = frame.entered.first() {
            self.transform_permanent(recipient);
        }
        self.commit_library_remainder(frame.owner, *frame);
        true
    }
    pub(super) fn entry_transform_choice_view(&self) -> Option<EntryTransformChoiceView> {
        let frame = self.state.resolving.as_ref()?.selection.as_ref()?;
        if !frame.transform_pending {
            return None;
        }
        let &object = frame.entered.first()?;
        (self.on_battlefield(object.card) && self.object_ref(object.card) == object).then(|| {
            EntryTransformChoiceView {
                object: self.object_view(object.card),
            }
        })
    }
    fn advance_library_face_down(&mut self, mut frame: Box<LibrarySelection>) -> bool {
        let controller = self.state.active_resolution().item.controller;
        let cause = if frame.destination == LibraryPickDestination::Manifest {
            FaceDownCause::Manifest
        } else {
            FaceDownCause::Cloak
        };
        // Each card from the same library is manifested or cloaked separately.
        // Keep the selected order across entry and replacement continuations.
        for _ in 0..frame.selected.len() {
            let object = frame
                .selected
                .pop()
                .or_rollback("remaining face-down selection");
            let entry = if frame.public {
                self.face_down_entry(object, controller, cause, false)
            } else {
                self.hidden_face_down_entry(object, controller, cause)
            };
            if let Some(entry) = entry {
                frame.entering = true;
                self.state.active_resolution_mut().selection = Some(frame);
                self.stage_entries(vec![entry], None);
                return true;
            }
        }
        if cause == FaceDownCause::Manifest
            && frame.spec.remainder == LibraryRemainder::OptionalBottom
        {
            let owner = frame.owner;
            frame
                .remaining
                .retain(|&object| exact_library_card(&self.state.objects, owner, object));
            if !frame.remaining.is_empty() {
                frame.entering = false;
                frame.ordering = true;
                frame.eligible.clear();
                frame.minimum = 0;
                frame.maximum = 0;
                self.state.active_resolution_mut().selection = Some(frame);
                self.state.pending = Pending::EffectLibrarySelection { player: controller };
                return true;
            }
        }
        self.commit_library_remainder(frame.owner, *frame);
        false
    }

    pub(super) fn finish_entered_library_selection(&mut self) -> bool {
        let resolution = self.state.active_resolution();
        let Some(frame) = resolution.selection.as_ref().filter(|frame| frame.entering) else {
            return false;
        };
        if frame.completion == LibrarySelectionCompletion::MayTransform
            && frame
                .entered
                .first()
                .is_some_and(|&object| self.can_transform_permanent(object))
        {
            let resolution = self.state.active_resolution_mut();
            let frame = resolution.selection.as_mut().or_rollback("selection");
            frame.entering = false;
            frame.transform_pending = true;
            self.state.pending = Pending::EffectOptional {
                player: frame.owner,
                skip_to: resolution.pc,
            };
            return true;
        }
        let resolution = self.state.active_resolution_mut();
        let mut frame = resolution.selection.take().or_rollback("selection");
        if matches!(
            frame.destination,
            LibraryPickDestination::Cloak | LibraryPickDestination::Manifest
        ) {
            return self.advance_library_face_down(frame);
        }
        if frame.destination == LibraryPickDestination::LandsTappedRestHand {
            self.library_selected_to_hand(&frame);
        } else {
            let completion = frame.completion;
            if matches!(
                completion,
                LibrarySelectionCompletion::BattlefieldFallbackToHand { .. }
                    | LibrarySelectionCompletion::TopLandFallbackToHand
            ) {
                self.library_selected_to_hand(&frame);
            }
            let entered = std::mem::take(&mut frame.entered);
            self.commit_library_remainder(frame.owner, *frame);
            if matches!(
                completion,
                LibrarySelectionCompletion::RememberEnteredCount(_)
            ) {
                self.state.active_resolution_mut().moved_count = Some(entered.len() as u64);
            } else if let LibrarySelectionCompletion::ReflexiveEntry { ability, .. } = completion
                && !entered.is_empty()
            {
                let item = self.state.active_resolution().item.clone();
                self.queue_reflexive_objects(&item, ability, entered);
            } else if completion == LibrarySelectionCompletion::SacrificeEnteredAtNextOwnEndStep
                && !entered.is_empty()
            {
                let item = self.state.active_resolution().item.clone();
                self.register_delayed_token_cleanup(
                    &item,
                    entered.into(),
                    temporary_tokens::TokenCleanup::OwnEndStepSacrifice,
                );
            }
        }
        false
    }
    pub(super) fn library_selection_view(&self, viewer: Player) -> Option<LibrarySelectionView> {
        if self.draw_look_pending() {
            return self.draw_look_view(viewer);
        }
        let resolution = self.state.resolving.as_ref()?;
        let current = resolution.selection.as_ref()?;
        let (f, chooser) =
            if current.completion == LibrarySelectionCompletion::RevealHandsInTurnOrder {
                let frame = if self.shares_information(viewer, current.owner) {
                    current
                } else {
                    current
                        .other_reveal
                        .as_ref()
                        .filter(|other| self.shares_information(viewer, other.owner))?
                };
                (frame, true)
            } else {
                (
                    current,
                    self.shares_information(
                        viewer,
                        current
                            .completion
                            .chooser(resolution.item.controller, current.owner),
                    ),
                )
            };
        let can_look = chooser || f.public;
        let private_picks = !chooser
            && f.public
            && f.spec.count == LibrarySelectionCount::DistinctPower
            && !f.ordering
            && matches!(self.state.pending, Pending::EffectLibrarySelection { .. });
        let private_order =
            !chooser && f.public && f.ordering && f.spec.remainder == LibraryRemainder::BottomAny;
        let revealed_pick = matches!(
            f.completion,
            LibrarySelectionCompletion::BattlefieldFallbackToHand { .. }
        ) || (f.destination.offers_optional_entry()
            && matches!(self.state.pending, Pending::EffectOptional { .. }));
        if !can_look && !revealed_pick {
            return None;
        }
        let visible =
            |object: &&ObjectRef| can_look && self.library_selection_object_available(f, **object);
        let remaining = if private_picks || private_order {
            // CR 401.4 keeps a chosen bottom order private even when the cards
            // were revealed. Show the revealed cohort in its original order.
            let hidden_choices = if private_order {
                &f.bottom
            } else {
                &f.selected
            };
            let mut revealed = linear::IdSet::objects(&f.remaining);
            for &object in hidden_choices {
                revealed.insert(linear::identity(Some(object)));
            }
            self.state.players[f.owner.index()]
                .library
                .iter()
                .rev()
                .filter(|&&id| revealed.contains(linear::identity(Some(self.object_ref(id)))))
                .take(revealed.len())
                .map(|&id| self.object_view(id))
                .collect()
        } else {
            f.remaining
                .iter()
                .filter(visible)
                .map(|r| self.object_view(r.card))
                .collect()
        };
        Some(LibrarySelectionView {
            remaining,
            candidates: if private_picks || private_order || !can_look {
                Vec::new()
            } else {
                self.choice_hint(|| self.library_candidates(f).collect())
            },
            selected: f
                .selected
                .iter()
                .filter(|object| {
                    !private_picks
                        && (f.completion != LibrarySelectionCompletion::MayPutLookedTopInGraveyard
                            || self.library_selection_object_available(f, **object))
                })
                .map(|r| self.object_view(r.card))
                .collect(),
            bottom: f
                .bottom
                .iter()
                .filter(|object| !private_order && visible(object))
                .map(|r| self.object_view(r.card))
                .collect(),
            minimum: f.minimum,
            maximum: if private_picks {
                f.remaining.len() + f.selected.len()
            } else {
                f.maximum
            },
            ordering: f.ordering,
            random: f.random,
            available_colors: f.available_colors,
            reveal: f.spec.reveal,
            public: f.public,
            simultaneous_look: f.completion == LibrarySelectionCompletion::RevealHandsInTurnOrder,
            other_private_look: current
                .other_reveal
                .as_deref()
                .filter(|other| {
                    self.shares_information(viewer, current.owner)
                        && self.shares_information(viewer, other.owner)
                })
                .into_iter()
                .flat_map(|other| {
                    self.state.players[other.owner.index()]
                        .library
                        .iter()
                        .rev()
                        .filter(|&&id| {
                            let exact = self.object_ref(id);
                            other.remaining.contains(&exact) || other.selected.contains(&exact)
                        })
                        .map(|&id| self.object_view(id))
                })
                .collect(),
            destination: match f.destination {
                _ if f
                    .alternating
                    .is_some_and(|picks| picks.next == AlternatingLibraryPick::Bottom) =>
                {
                    "bottom"
                }
                LibraryPickDestination::BattlefieldIfManaValueAtMostElseHand(_) => {
                    unreachable!("normalized before frame creation")
                }
                LibraryPickDestination::LandsTappedRestHand => "lands_tapped_rest_hand",
                LibraryPickDestination::MayEnterBattlefieldOnOwnTurn => {
                    "may_enter_battlefield_on_own_turn"
                }
                LibraryPickDestination::MayEnterBattlefield { .. } => "may_enter_battlefield",
                LibraryPickDestination::HandOrBattlefieldAtAmount { .. } => {
                    "choose_hand_or_battlefield"
                }
                LibraryPickDestination::Hand => "hand",
                LibraryPickDestination::Graveyard => "graveyard",
                LibraryPickDestination::Battlefield
                | LibraryPickDestination::BattlefieldWithCounters(_)
                | LibraryPickDestination::BattlefieldWithCountersAtMost { .. } => "battlefield",
                LibraryPickDestination::BattlefieldTapped => "battlefield_tapped",
                LibraryPickDestination::Cloak => "cloak",
                LibraryPickDestination::Manifest => "manifest",
                LibraryPickDestination::BattlefieldTappedAttacking => {
                    "battlefield_tapped_attacking"
                }
                LibraryPickDestination::Bottom => "bottom",
                LibraryPickDestination::Top => "top",
                LibraryPickDestination::Hideaway => "hideaway",
                LibraryPickDestination::Exile => "exile",
                LibraryPickDestination::ExilePlotted => "exile_plotted",
                LibraryPickDestination::ExileFaceDownRemember { .. } => "exile_face_down",
                LibraryPickDestination::ExileCastThisTurn => "exile_cast_this_turn",
                LibraryPickDestination::ExilePlayThisTurn => "exile_play_this_turn",
                LibraryPickDestination::ExileCastFreeThisTurn => "exile_cast_free_this_turn",
                LibraryPickDestination::ExileFaceDownPlay { .. } => "exile_face_down_play",
                LibraryPickDestination::ExileFaceDownCast { .. } => "exile_face_down_cast",
                LibraryPickDestination::ExileFaceDownCastByKind(_) => "exile_face_down_play",
            },
            remainder: match f.spec.remainder {
                LibraryRemainder::OneToGraveyardThenLastToBottom => {
                    "one_to_graveyard_then_last_to_bottom"
                }
                LibraryRemainder::OneToBottomThenExileLastToPlay => {
                    "one_to_bottom_then_exile_last_to_play"
                }
                LibraryRemainder::ExileWithCounter(_) => "exile_with_counter",
                LibraryRemainder::Keep => "keep",
                LibraryRemainder::OptionalGraveyard => "optional_graveyard",
                LibraryRemainder::OptionalBottom => "optional_bottom",
                LibraryRemainder::Graveyard => "graveyard",
                LibraryRemainder::Hand | LibraryRemainder::HandWithBattlefieldEntries => "hand",
                LibraryRemainder::Shuffle => "shuffle",
                LibraryRemainder::BottomAny => "bottom_any",
                LibraryRemainder::BottomRandom => "bottom_random",
            },
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn exact_library_card(
    objects: &legality_work::object_store::Table,
    owner: Player,
    object: ObjectRef,
) -> bool {
    objects.get(object.card as usize).is_some_and(|card| {
        card.generation == object.generation
            && card.zone == Zone::Library
            && card.owner == owner
            && card.is_card()
    })
}
