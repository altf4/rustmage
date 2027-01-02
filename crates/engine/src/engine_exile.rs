//! Face-up exile and the paired one-shot returns of CR610.3.
use super::*;
use crate::SearchFilter;
use crate::cards::{
    ExileAccess, ExileCastColor, ExileFollowUp, ExileGrant, ExilePayment, ExileRecipient,
    ExileWindow, LibraryExile,
};
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Default)]
pub(super) struct ExileCastModifiers {
    pub any_type: bool,
    pub any_color: bool,
    pub exile_on_graveyard: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum FreeExileAccess {
    Play,
    Cast,
    CastNoncreature,
}

/// Independent paid play permission for one exact face-up exile incarnation.
/// The deadline is inclusive through priority in that turn, and expires during
/// cleanup alongside other until-end-of-turn effects (CR514.2).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ExilePlayPermission {
    pub object: ObjectRef,
    pub player: Player,
    /// Exact permanent that supplies a source-dependent permission or lore history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<ObjectRef>,
    pub expiry: ExilePlayExpiry,
    pub spend_any_mana: bool,
    /// The exact exiled card can spend any color, while explicit {C} still requires colorless.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub spend_any_color: bool,
    /// A cast permission never authorizes a land play.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cast_only: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub land_only: bool,
    pub exile_on_graveyard: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bottom_on_graveyard: bool,
    /// This permission requires life instead of the chosen spell face's mana cost.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub life_instead_of_mana: bool,
    /// This origin permission requires the free alternative, not a paid cast.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub without_paying_mana_cost: bool,
    /// Check the proposed spell face, not the physical card's front.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub free_cast_noncreature_only: bool,
    /// An ordinary play permission also offers this subtype's spells for free.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free_cast_subtype: Option<&'static str>,
    /// A distinct permission to cast for {2} instead of its mana cost.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub airbend: bool,
    /// The linked provider grants its controller a waterbend alternative this turn.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub waterbend: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_subtype: Option<&'static str>,
    /// When the permission requires a subtype, require the same permanent to have one of these kinds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_kinds: Option<std::num::NonZeroU16>,
    /// Restrict only this permission by the colors of the selected spell face.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell_color_count: Option<crate::cards::ColorCount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell_color: Option<crate::cards::ChoiceColor>,
    /// A paid cast must match one of these types on its chosen spell face.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell_kinds: Option<std::num::NonZeroU16>,
    /// A distinct play permission: charge this generic fee for spells, or
    /// put a land played via this permission onto the battlefield tapped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub play_surcharge: Option<std::num::NonZeroU32>,
}
/// Deadline boundaries refer to actual turns, never to skipped turn candidates.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ExilePlayExpiry {
    WhileExiled,
    /// Each turn, an earlier spell cast by the exact card's owner enables this permission.
    WhileExiledAfterCastingSpell,
    /// Reopens each turn with a matching declaration, even if the attacker left play.
    WhileExiledAfterAttackingWithSubtype(&'static str),
    /// A resolution-created allowance lasts only during uninterrupted control of its source.
    WhileSourceControlled,
    /// Granted by the exact command-zone emblem, independent of its originating permanent.
    WhileSourceEmblem,
    Turn(u32),
    EndOfNextTurn,
    StartOfNextTurn(Player),
    StartOfNextEndStep(Player),
    /// Replaced by the same player's next actual exile with this exact source.
    UntilSourceExilesAnother(ObjectRef),
    /// Active in turns with a positive lore placement by the granted player on the source.
    SourceLoreTurns,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ExilePlayExpiry {
    pub(super) fn active(self, turn: u32) -> bool {
        match self {
            Self::Turn(deadline) => deadline >= turn,
            _ => true,
        }
    }
    pub(super) fn reach_next_turn(&mut self, turn: u32) {
        if *self == Self::EndOfNextTurn {
            *self = Self::Turn(turn);
        }
    }
    pub(super) fn ends_in_cleanup(self, turn: u32) -> bool {
        matches!(self, Self::Turn(deadline) if deadline <= turn)
    }
}
/// Exact top-card selection, bounded only by the finite library's length.
/// Keep the full rules scalar until that bound makes conversion address-safe.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn top_library_cards(game: &Game, player: Player, amount: u128) -> Vec<CardId> {
    let library = &game.state.players[player.index()].library;
    let count = usize::try_from(amount.min(library.len() as u128)).capacity("top library cards");
    library
        .iter()
        .rev()
        .copied()
        .filter(|&id| game.state.objects[id as usize].is_card())
        .take(count)
        .collect()
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// The linked permission is controlled by the source's current controller
    /// and follows its ability and threshold, not the entry trigger's controller.
    pub(super) fn threshold_linked_source(&self, card: CardId) -> Option<(ObjectRef, Option<u64>)> {
        let reference = self.object_ref(card);
        self.state
            .linked_choices
            .as_ref()?
            .null_cast_links
            .iter()
            .find(|link| link.exiled == reference)
            .map(|link| (link.source, link.ability_origin))
    }
    fn can_cast_threshold_linked_exile(&self, player: Player, card: CardId) -> bool {
        let Some(object) = self.state.objects.get(card as usize) else {
            return false;
        };
        object.zone == Zone::Exile
            && !object.card.is_land()
            && self
                .threshold_linked_source(card)
                .is_some_and(|source| threshold_linked_source_available(self, player, source))
    }
    pub(super) fn can_play_exiled(&self, player: Player, card: CardId) -> bool {
        self.can_cast_prepared(player, card)
            || self.can_play_adventure(player, card)
            || self.can_cast_exiled_card(player, card)
    }
    /// Permissions to cast the card for a mana cost, including an alternate
    /// spell face. Adventure's own right applies only to its normal face.
    pub(super) fn can_cast_exiled_card(&self, player: Player, card: CardId) -> bool {
        self.can_cast_exiled_independently(player, card)
            || self.linked_exile_play(player, card).is_some()
    }
    pub(super) fn can_cast_exiled_independently(&self, player: Player, card: CardId) -> bool {
        self.can_cast_self_from_exile(player, card)
            || self.can_play_owned_countered_exile(player, card)
            || (self.opposing_ice_exile(player, card)
                && cast_origins::has_fragment(self, player, |fragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::CastOpponentsIceExileWithSnowMana
                    )
                }))
            || self.can_cast_threshold_linked_exile(player, card)
            || self.can_play_foreign_stash(player, card)
            || self.can_cast_warped(player, card)
            || self.has_printed_cost_exile_permission(player, card)
            || self.has_linked_play_permission(player, card)
    }
    pub(super) fn opposing_ice_exile(&self, player: Player, card: CardId) -> bool {
        self.state.objects.get(card as usize).is_some_and(|object| {
            object.zone == Zone::Exile
                && object.owner != player
                && object.is_card()
                && self.counter_count(card, CounterKind::Ice) != 0
                && !self.exiled_face_down(self.object_ref(card))
        })
    }
    fn can_play_owned_countered_exile(&self, player: Player, id: CardId) -> bool {
        let Some(card) = self.state.objects.get(id as usize) else {
            return false;
        };
        card.zone == Zone::Exile
            && card.owner == player
            && card.is_card()
            && self.counter_amounts(id).has_any()
            && (!self.exiled_face_down(self.object_ref(id))
                || self.can_view_hideaway(player, self.object_ref(id)))
            && cast_origins::has_fragment(
                self,
                player,
                |fragment| matches!(fragment, crate::cards::StaticAbilityFragment::PlayOwnedExileWithCounter(kind) if self.counter_count(id, *kind) != 0),
            )
    }
    fn can_cast_self_from_exile(&self, player: Player, card: CardId) -> bool {
        self.state.objects.get(card as usize).is_some_and(|object| {
            object.zone == Zone::Exile
                && object.is_card()
                && object.owner == player
                && !self.exiled_face_down(self.object_ref(card))
                && object.card.self_exile_cast()
        })
    }
    pub(super) fn has_printed_cost_exile_permission(&self, player: Player, card: CardId) -> bool {
        let object = self.object_ref(card);
        ability_evaluation::exile_permissions_for(self, card)
            .iter()
            .any(|p| {
                p.play_surcharge.is_none()
                    && !p.land_only
                    && !p.life_instead_of_mana
                    && !p.without_paying_mana_cost
                    && !p.airbend
                    && !p.waterbend
                    && p.spell_color_count.is_none()
                    && p.spell_color.is_none()
                    && p.spell_kinds.is_none()
                    && p.player == player
                    && p.object == object
                    && p.expiry.active(self.state.turn)
                    && self.exile_permission_guard(p)
            })
    }
    /// A filtered permission grants only the selected face even when the
    /// physical card has other faces with different characteristics.
    pub(super) fn can_cast_exiled_face(
        &self,
        player: Player,
        card: CardId,
        face: CastFace,
        definition: Card,
    ) -> bool {
        let ordinary = if face == CastFace::Normal {
            self.can_play_exiled(player, card)
        } else {
            self.can_cast_exiled_card(player, card)
        };
        ordinary
            || (!definition.is_land()
                && self.has_filtered_exile_permission(player, card, Some(definition)))
    }

    pub(super) fn has_filtered_exile_permission(
        &self,
        player: Player,
        card: CardId,
        definition: Option<Card>,
    ) -> bool {
        let object = self.object_ref(card);
        ability_evaluation::exile_permissions_for(self, card)
            .iter()
            .any(|permission| {
                permission.player == player
                    && permission.object == object
                    && permission.expiry.active(self.state.turn)
                    && (permission.spell_color_count.is_some()
                        || permission.spell_color.is_some()
                        || permission.spell_kinds.is_some())
                    && definition.is_none_or(|definition| {
                        let colors = definition.colors();
                        permission.spell_kinds.is_none_or(|kinds| {
                            self.spell_face_kinds_for(player, object, definition) & kinds.get() != 0
                        }) && permission
                            .spell_color_count
                            .is_none_or(|count| count.matches(colors))
                            && permission
                                .spell_color
                                .is_none_or(|color| colors & (1 << color.index()) != 0)
                    })
                    && self.exile_permission_guard(permission)
            })
    }

    pub(super) fn can_play_exiled_land(&self, player: Player, card: CardId) -> bool {
        self.can_play_exiled_land_independently(player, card)
            || self.linked_exile_play(player, card).is_some()
    }
    pub(super) fn can_play_exiled_land_independently(&self, player: Player, card: CardId) -> bool {
        self.can_play_foreign_stash(player, card)
            || self.can_play_owned_countered_exile(player, card)
            || self.can_play_adventure(player, card)
            || ability_evaluation::exile_permissions_for(self, card)
                .iter()
                .any(|p| {
                    p.play_surcharge.is_none()
                        && !p.airbend
                        && !p.waterbend
                        && p.player == player
                        && p.object == self.object_ref(card)
                        && p.expiry.active(self.state.turn)
                        && self.exile_permission_guard(p)
                        && !p.cast_only
                })
            || self.has_linked_life_play_permission(player, card)
            || self.has_linked_play_permission(player, card)
    }
    pub(super) fn select_ordinary_paid_exile_cast(&mut self, stack: u64) {
        if let Some(approval) = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|data| data.play_approvals.iter_mut().find(|row| row.0 == stack))
        {
            // An independent free cast permission cannot replace the chosen paid route.
            approval.2 = false;
        }
    }
    pub(super) fn exile_cast_modifiers(&self, player: Player, card: CardId) -> ExileCastModifiers {
        if self.state.objects[card as usize].zone != Zone::Exile {
            return ExileCastModifiers::default();
        }
        ability_evaluation::exile_permissions_for(self, card)
            .iter()
            .filter(|row| {
                row.player == player
                    && row.object == self.object_ref(card)
                    && row.expiry.active(self.state.turn)
                    && self.exile_permission_guard(row)
            })
            .fold(ExileCastModifiers::default(), |mut flags, row| {
                flags.any_type |= row.spend_any_mana;
                flags.any_color |= row.spend_any_color;
                flags.exile_on_graveyard |= row.exile_on_graveyard;
                flags
            })
    }
    pub(super) fn end_source_bound_exile_permissions(&mut self, source: ObjectRef) {
        self.end_controlled_exile_allowances(&[source]);
        self.state.exile_permissions.retain(|row| {
            row.source != Some(source) || row.expiry == ExilePlayExpiry::SourceLoreTurns
        });
    }
    pub(super) fn grant_source_bound_exile_cast(
        &mut self,
        source: ObjectRef,
        player: Player,
        object: ObjectRef,
    ) {
        if self.object_ref(source.card) != source
            || !self.on_battlefield(source.card)
            || self.state.objects[source.card as usize].controller != player
            || self.object_ref(object.card) != object
            || self.state.objects[object.card as usize].zone != Zone::Exile
            || self.current_kinds(object.card) & 12 == 0
        {
            return;
        }
        self.grant_exile_play_permission(player, object, false);
        let row = self
            .state
            .exile_permissions
            .iter_mut()
            .find(|r| r.object == object && r.player == player)
            .or_rollback("grant source bound exile cast");
        row.source = Some(source);
        row.cast_only = true;
        row.spend_any_mana = true;
        row.expiry = ExilePlayExpiry::WhileExiled;
    }
    pub(super) fn exile_until_total_mana_value(
        &mut self,
        owner: Player,
        minimum: u16,
        free_cast_for: Option<Player>,
    ) {
        let mut needed = u64::from(minimum);
        while needed > 0 {
            let Some(id) = self.top_library_card(owner) else {
                break;
            };
            let event = self.move_object(id, Zone::Exile);
            if !event.moved {
                // The same card is still on top. The instruction cannot reach another card.
                break;
            }
            if event.destination == Zone::Exile {
                needed = needed.saturating_sub(self.object_mana_value(event.after.card));
                if let Some(player) = free_cast_for {
                    self.grant_exile_free_permission_until_end(player, event.after);
                }
            }
        }
    }
    pub(super) fn exile_targets_for_modified_cast(&mut self, item: &SpellView) {
        let ids = item
            .targets
            .iter()
            .filter(|&&bound| self.same_target_object(bound))
            .filter_map(|bound| {
                if let Target::Card(id) = bound.target {
                    Some(id)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile && event.was_card {
                self.grant_exile_play_permission(item.controller, event.after, false);
                for row in &mut self.state.exile_permissions {
                    if row.player == item.controller && row.object == event.after {
                        row.spend_any_mana = true;
                        row.exile_on_graveyard = true;
                    }
                }
            }
        }
        self.finish_zone_events(&events, &[]);
    }
    pub(super) fn exile_random_hand_card_remember(&mut self, players: PlayerSet, item: &SpellView) {
        self.state.active_resolution_mut().milled.clear();
        let Some(player) = self.program_players(players, item).next() else {
            return;
        };
        let mut selected = Vec::new();
        self.select_random_hand_cards(player, 1, &mut selected);
        if let Some(card) = selected.pop() {
            let movement = self.entry_move(card, Zone::Exile, false);
            self.stage_entries_remembering_objects(vec![movement], Zone::Exile, None);
        }
    }

    pub(super) fn exact_remembered_exile(&self) -> Option<ObjectRef> {
        let object = *self.state.resolving.as_ref()?.milled.first()?;
        (self.object_ref(object.card) == object
            && self.state.objects[object.card as usize].zone == Zone::Exile)
            .then_some(object)
    }

    pub(super) fn offer_remembered_exile_land_or_free_cast(&mut self, player: Player) -> bool {
        let Some(object) = self.exact_remembered_exile() else {
            return false;
        };
        if self.state.objects[object.card as usize].card.is_land() {
            let skip_to = self.state.active_resolution().pc;
            self.state.pending = Pending::EffectOptional { player, skip_to };
        } else {
            self.state.active_resolution_mut().milled.clear();
            self.offer_exact_free_cast(player, object, Zone::Exile, None);
        }
        true
    }

    pub(super) fn complete_optional_remembered_exile_land(&mut self, accept: bool) {
        let resolution = self.state.active_resolution();
        if resolution.program.get(resolution.pc.saturating_sub(1))
            != Some(&Instruction::MayDeployRememberedExileLandOrCastFree)
        {
            return;
        }
        let player = resolution.item.controller;
        let land = self
            .exact_remembered_exile()
            .filter(|&object| self.state.objects[object.card as usize].card.is_land());
        self.state.active_resolution_mut().milled.clear();
        if accept && let Some(land) = land {
            let mut movement = self.entry_move(land.card, Zone::Battlefield, false);
            movement.controller = player;
            self.stage_entries(vec![movement], None);
        }
    }

    fn random_graveyard_cards(
        &mut self,
        player: Player,
        amount: usize,
        eligible: impl Fn(Card) -> bool,
    ) -> Vec<CardId> {
        let mut candidates: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                (object.zone == Zone::Graveyard
                    && object.owner == player
                    && object.is_card()
                    && eligible(object.card))
                .then_some(id as CardId)
            })
            .collect();
        if candidates.len() > amount {
            for index in 0..amount {
                let remaining = candidates.len() - index;
                let selected = index + self.state.rng.below(remaining as u64) as usize;
                candidates.swap(index, selected);
            }
            candidates.truncate(amount);
        }
        candidates
    }

    pub(super) fn exile_random_graveyard_play(&mut self, player: Player) {
        let cards = self.random_graveyard_cards(player, 1, |_| true);
        if cards.is_empty() {
            return;
        }
        let events = self.move_objects_raw(&cards, Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                self.grant_exile_play_permission(player, event.after, false);
            }
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn return_random_graveyard_creature(&mut self, player: Player, exile_on_exit: bool) {
        // Selection is part of resolution, after any payment. Entry restrictions
        // apply to the sampled card even if it cannot enter.
        let moves = self
            .random_graveyard_cards(player, 1, Card::is_creature)
            .into_iter()
            .map(|card| {
                let mut movement = self.entry_move(card, Zone::Battlefield, false);
                movement.controller = player;
                movement.exile_on_exit = exile_on_exit;
                movement
            })
            .collect();
        self.stage_entries(moves, None);
    }

    pub(super) fn return_random_graveyard_card_by_type(&mut self, player: Player) {
        let Some(id) = self.random_graveyard_cards(player, 1, |_| true).pop() else {
            return;
        };
        // Sample first, then apply entry restrictions to that one creature.
        // A prohibited entry neither returns the creature to hand nor rerolls.
        if self.current_kinds(id) & crate::cards::CREATURE_KIND != 0 {
            let mut movement = self.entry_move(id, Zone::Battlefield, false);
            movement.controller = player;
            self.stage_entries(vec![movement], None);
        } else {
            let event = self.move_object(id, Zone::Hand);
            if event.moved && event.destination == Zone::Hand {
                self.remember_public_hand(event.after);
            }
        }
    }

    pub(super) fn return_random_graveyard_card_to_hand(
        &mut self,
        player: Player,
        filter: crate::cards::CastFilter,
    ) {
        if let Some(id) = self
            .random_graveyard_cards(player, 1, |card| filter.matches(card))
            .pop()
        {
            self.move_object(id, Zone::Hand);
        }
    }

    pub(super) fn exile_random_graveyard_permanent(&mut self, player: Player) -> Option<Card> {
        let cards = self.random_graveyard_cards(player, 1, |card| {
            card.kind_mask() & (1 | 2 | 16 | 32 | 64 | crate::cards::BATTLE_KIND) != 0
        });
        if cards.is_empty() {
            return None;
        }
        let events = self.move_objects_raw(&cards, Zone::Exile);
        self.finish_zone_events(&events, &[]);
        let event = &events[0];
        let exiled = &self.state.objects[event.after.card as usize];
        (event.moved
            && event.was_card
            && event.destination == Zone::Exile
            && exiled.zone == Zone::Exile
            && self.object_ref(event.after.card) == event.after)
            .then(|| exiled.card.front_face())
    }

    pub(super) fn exile_random_graveyard_remember(
        &mut self,
        player: Player,
        amount: u16,
        filter: crate::cards::CastFilter,
    ) {
        let cards =
            self.random_graveyard_cards(player, usize::from(amount), |card| filter.matches(card));
        let events = self.move_objects_raw(&cards, Zone::Exile);
        self.state.active_resolution_mut().milled = events
            .iter()
            .filter(|event| event.moved && event.was_card && event.destination == Zone::Exile)
            .flat_map(ZoneChange::objects_after)
            .collect();
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn exile_random_graveyard_card_linked(
        &mut self,
        item: &SpellView,
        filter: SearchFilter,
    ) {
        let cards = self.random_graveyard_cards(item.controller, 1, |card| filter.matches(card));
        if !cards.is_empty() {
            self.exile_objects_linked(item, &cards);
        }
    }

    pub(super) fn grant_exiled_cards(
        &mut self,
        item: &SpellView,
        grant: ExileGrant,
        cards: impl IntoIterator<Item = ObjectRef>,
    ) {
        let recipient = match grant.recipient {
            ExileRecipient::Owner => None,
            ExileRecipient::Player(players) => {
                let Some(player) = self.program_players(players, item).next() else {
                    return;
                };
                Some(player)
            }
        };
        let mut replaced = [false; 2];
        for object in cards {
            let current = &self.state.objects[object.card as usize];
            if current.zone != Zone::Exile || self.object_ref(object.card) != object {
                continue;
            }
            let player = recipient.unwrap_or(current.owner);
            match grant.access {
                ExileAccess::Lands => {
                    let card = current.card;
                    if !card.is_land()
                        && (card.transforming_double_face()
                            || !card.back_face().is_some_and(|back| back.is_land()))
                    {
                        continue;
                    }
                }
                ExileAccess::CastMatching(ExileCastColor::ExiledCard(color))
                    if ability_world::CharacteristicWorld::colors(self, object.card)
                        & (1 << item.words().color(color).index())
                        == 0 =>
                {
                    continue;
                }
                _ => {}
            }

            let mut linked = None;
            let expiry = match grant.window {
                ExileWindow::ThisTurn => ExilePlayExpiry::Turn(self.state.turn),
                ExileWindow::ThroughNextTurn => ExilePlayExpiry::EndOfNextTurn,
                ExileWindow::UntilNextEndStep => {
                    ExilePlayExpiry::StartOfNextEndStep(item.controller)
                }
                ExileWindow::WhileExiled | ExileWindow::WhileControlling(_) => {
                    ExilePlayExpiry::WhileExiled
                }
                ExileWindow::AfterCastingSpell => ExilePlayExpiry::WhileExiledAfterCastingSpell,
                ExileWindow::AfterAttackingWith(subtype) => {
                    ExilePlayExpiry::WhileExiledAfterAttackingWithSubtype(subtype)
                }
                ExileWindow::UntilSourceExilesAnother => {
                    let Some(source) = item.source else {
                        continue;
                    };
                    let expiry = ExilePlayExpiry::UntilSourceExilesAnother(source.object);
                    // Replace the previous batch only after an actual exile.
                    if !std::mem::replace(&mut replaced[player.index()], true) {
                        self.state
                            .exile_permissions
                            .retain(|row| row.player != player || row.expiry != expiry);
                    }
                    expiry
                }
                ExileWindow::WhileSourceControlled => {
                    let Some(source) = item.source else {
                        continue;
                    };
                    if !self.on_battlefield(source.id)
                        || self.object_ref(source.id) != source.object
                        || self.state.objects[source.id as usize].controller != player
                    {
                        continue;
                    }
                    linked = Some(source.object);
                    ExilePlayExpiry::WhileExiled
                }
                ExileWindow::SourceLoreTurns => {
                    let source = item
                        .source
                        .or_rollback("lore permission has a source")
                        .object;
                    if !(self.on_battlefield(source.card) && self.object_ref(source.card) == source)
                        && !counter_placement_history::lore_placed(
                            &self.state.counter_placement_history,
                            source,
                            player,
                        )
                    {
                        continue;
                    }
                    linked = Some(source);
                    ExilePlayExpiry::SourceLoreTurns
                }
            };
            let cast_only = matches!(
                grant.access,
                ExileAccess::Cast | ExileAccess::CastMatching(_)
            );
            let Some(permission) =
                self.grant_exile_play_permission_with_expiry(player, object, linked, expiry)
            else {
                continue;
            };
            permission.cast_only = cast_only;
            permission.land_only = grant.access == ExileAccess::Lands;
            if let ExileAccess::CastMatching(condition) = grant.access {
                match condition {
                    ExileCastColor::ExiledCard(_) => {}
                    ExileCastColor::Spell(color) => {
                        permission.spell_color = Some(item.words().color(color))
                    }
                    ExileCastColor::SpellColorCount(count) => {
                        permission.spell_color_count = Some(count)
                    }
                }
            }
            if let ExileWindow::WhileControlling(subtype) = grant.window {
                permission.requires_subtype = Some(subtype);
            }
            match grant.payment {
                ExilePayment::Normal => {}
                ExilePayment::AnyColor => permission.spend_any_color = true,
                ExilePayment::AnyType => permission.spend_any_mana = true,
                ExilePayment::LifeInsteadOfMana => permission.life_instead_of_mana = true,
                ExilePayment::FreeForSubtype(subtype) => {
                    permission.free_cast_subtype = Some(subtype)
                }
            }
        }
    }
    pub(super) fn grant_remembered_exiles(&mut self, item: &SpellView, grant: ExileGrant) {
        let cards = std::mem::take(&mut self.state.active_resolution_mut().milled);
        self.grant_exiled_cards(item, grant, cards);
    }

    pub(super) fn exile_library_batch(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        amount: u128,
        result: LibraryExile,
    ) {
        let ids = self
            .program_players(players, item)
            .flat_map(|player| top_library_cards(self, player, amount))
            .collect::<Vec<_>>();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        let actual = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile);
        match result {
            LibraryExile::Only => {}
            LibraryExile::PlayFreeThisTurn | LibraryExile::CastNoncreatureFreeThisTurn => {
                let access = if result == LibraryExile::CastNoncreatureFreeThisTurn {
                    FreeExileAccess::CastNoncreature
                } else {
                    FreeExileAccess::Play
                };
                for object in actual.flat_map(|event| event.objects_after()) {
                    self.grant_exile_free_permission_with_expiry(
                        item.controller,
                        object,
                        ExilePlayExpiry::Turn(self.state.turn),
                        access,
                        false,
                    );
                }
            }
            LibraryExile::Grant(grant) => {
                self.grant_exiled_cards(
                    item,
                    grant,
                    actual.flat_map(|event| event.objects_after()),
                );
            }
            LibraryExile::Remember | LibraryExile::Link | LibraryExile::Append => {
                if result == LibraryExile::Link {
                    self.remember_linked_exile_events(item, &events);
                }
                let resolution = self.state.active_resolution_mut();
                resolution.exiled_library_land =
                    actual.clone().any(|event| event.before.kinds & 2 != 0);
                resolution.exiled_library_nonland =
                    actual.clone().any(|event| event.before.kinds & 2 == 0);
                if result != LibraryExile::Append {
                    resolution.milled.clear();
                }
                resolution
                    .milled
                    .extend(actual.flat_map(|event| event.objects_after()));
            }
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn exile_for_draw(&mut self, player: Player, amount: u128) {
        let cards = top_library_cards(self, player, amount);
        let events = self.move_objects_raw(&cards, Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                self.grant_exile_play_permission(player, event.after, false);
            }
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn put_counters_on_remembered_exiles(&mut self, kind: CounterKind, amount: u16) {
        let objects = self.state.active_resolution().milled.clone();
        for object in objects {
            let current = &self.state.objects[object.card as usize];
            if current.zone == Zone::Exile
                && current.is_card()
                && self.object_ref(object.card) == object
            {
                // This is a card in exile. Replacement effects on permanent counter placements
                // are restricted to the battlefield.
                self.add_counter(object.card, kind, u64::from(amount));
            }
        }
    }

    pub(super) fn exile_each_top_with_collection_counter(&mut self, controller: Player) {
        let cards = [self.state.active, self.state.active.other()]
            .into_iter()
            .filter_map(|player| self.top_library_card(player))
            .collect::<Vec<_>>();
        let events = self.move_objects_raw(&cards, Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile && event.was_card {
                self.add_counter(event.after.card, CounterKind::Collection, 1);
                self.state
                    .linked_choices
                    .get_or_insert_default()
                    .collected_exiles
                    .push(linked_choices::CollectedExile {
                        object: event.after,
                        player: controller,
                    });
            }
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn player_collected_exile(&self, player: Player, object: ObjectRef) -> bool {
        self.state.linked_choices.as_ref().is_some_and(|state| {
            ability_evaluation::exile_index(self).map_or_else(
                || {
                    state
                        .collected_exiles
                        .iter()
                        .any(|row| row.player == player && row.object == object)
                },
                |index| index.collected(object, player),
            ) && self.is_exact_face_up_exile_card(object)
                && self.counter_count(object.card, CounterKind::Collection) != 0
        })
    }

    pub(super) fn visit_collected_exile_lands(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = self.object_ref(card);
        if !sorcery || !self.player_collected_exile(actor, object) {
            return false;
        }
        self.source_play_sources(actor, SourcePlayKind::CollectedExile, None)
            .into_iter()
            .any(|source| {
                self.visit_permitted_exile_lands(
                    actor,
                    object,
                    LandPlayPermission::CollectedExile { source },
                    emit,
                )
            })
    }

    pub(super) fn exile_each_top_play_own_and_lesser_free(&mut self, player: Player) {
        let cards: Vec<_> = [self.state.active, self.state.active.other()]
            .into_iter()
            .filter_map(|owner| self.top_library_card(owner))
            .collect();
        let events = self.move_objects_raw(&cards, Zone::Exile);
        let exiled = || {
            events
                .iter()
                .filter(|event| event.moved && event.destination == Zone::Exile)
        };
        if let Some(owned) = exiled().find(|event| event.before.owner == player) {
            let maximum = self.object_mana_value(owned.after.card);
            for event in exiled() {
                if event.after == owned.after || self.object_mana_value(event.after.card) < maximum
                {
                    self.grant_exile_free_permission_with_expiry(
                        player,
                        event.after,
                        ExilePlayExpiry::Turn(self.state.turn),
                        FreeExileAccess::Play,
                        false,
                    );
                }
            }
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn grant_exile_play_permission(
        &mut self,
        player: Player,
        object: ObjectRef,
        next_turn: bool,
    ) {
        let expiry = if next_turn {
            ExilePlayExpiry::EndOfNextTurn
        } else {
            ExilePlayExpiry::Turn(self.state.turn)
        };
        self.grant_exile_play_permission_with_expiry(player, object, None, expiry);
    }

    pub(super) fn grant_exile_play_permission_with_expiry(
        &mut self,
        player: Player,
        object: ObjectRef,
        source: Option<ObjectRef>,
        expiry: ExilePlayExpiry,
    ) -> Option<&mut ExilePlayPermission> {
        if self.object_ref(object.card) != object
            || self.state.objects[object.card as usize].zone != Zone::Exile
        {
            return None;
        }
        let at = self
            .state
            .exile_permissions
            .partition_point(|p| p.object.card < object.card);
        self.state.exile_permissions.insert(
            at,
            ExilePlayPermission {
                source,
                object,
                player,
                expiry,
                spend_any_mana: false,
                spend_any_color: false,
                cast_only: false,
                land_only: false,
                exile_on_graveyard: false,
                bottom_on_graveyard: false,
                life_instead_of_mana: false,
                without_paying_mana_cost: false,
                free_cast_noncreature_only: false,
                free_cast_subtype: None,
                airbend: false,
                waterbend: false,
                requires_subtype: None,
                provider_kinds: None,
                spell_color_count: None,
                spell_color: None,
                spell_kinds: None,
                play_surcharge: None,
            },
        );
        Some(&mut self.state.exile_permissions[at])
    }

    pub(super) fn grant_face_down_exile_play(
        &mut self,
        object: ObjectRef,
        beneficiaries: &[Player],
        spend_any_mana: bool,
    ) {
        self.grant_face_down_exile_permission(object, beneficiaries, spend_any_mana, false);
    }

    pub(super) fn grant_face_down_exile_permission(
        &mut self,
        object: ObjectRef,
        beneficiaries: &[Player],
        spend_any_mana: bool,
        cast_only: bool,
    ) {
        let viewers = beneficiaries
            .iter()
            .fold(0u8, |mask, player| mask | (1 << player.index()));
        self.remember_face_down_exile(object, viewers, None);
        for &player in beneficiaries {
            let permission = self
                .grant_exile_play_permission_with_expiry(
                    player,
                    object,
                    None,
                    ExilePlayExpiry::WhileExiled,
                )
                .or_rollback("face-down play permission requires an exact exile object");
            permission.spend_any_mana = spend_any_mana;
            permission.cast_only = cast_only;
        }
    }

    pub(super) fn grant_face_down_exile_cast_by_kind(
        &mut self,
        player: Player,
        object: ObjectRef,
        kinds: u16,
    ) {
        let kinds = std::num::NonZeroU16::new(kinds).or_rollback("face-down spell kind mask");
        self.remember_face_down_exile(object, 1 << player.index(), None);
        let permission = self
            .grant_exile_play_permission_with_expiry(
                player,
                object,
                None,
                ExilePlayExpiry::WhileExiled,
            )
            .or_rollback("face-down cast permission requires an exact exile object");
        permission.cast_only = true;
        permission.spell_kinds = Some(kinds);
    }

    pub(super) fn grant_taxed_exile_play(
        &mut self,
        player: Player,
        object: ObjectRef,
        surcharge: std::num::NonZeroU32,
    ) {
        if let Some(permission) = self.grant_exile_play_permission_with_expiry(
            player,
            object,
            None,
            ExilePlayExpiry::WhileExiled,
        ) {
            permission.play_surcharge = Some(surcharge);
        }
    }

    pub(super) fn grant_exiled_creature_cast_while_control_planeswalker(
        &mut self,
        player: Player,
        subtype: &'static str,
    ) {
        let exiled = std::mem::take(&mut self.state.active_resolution_mut().milled);
        for object in exiled {
            if self.object_ref(object.card) == object
                && self.state.objects[object.card as usize].zone == Zone::Exile
                && self.current_kinds(object.card) & 1 != 0
                && let Some(permission) = self.grant_exile_play_permission_with_expiry(
                    player,
                    object,
                    None,
                    ExilePlayExpiry::WhileExiled,
                )
            {
                permission.cast_only = true;
                permission.requires_subtype = Some(subtype);
                permission.provider_kinds =
                    std::num::NonZeroU16::new(crate::cards::PLANESWALKER_KIND);
            }
        }
    }

    pub(super) fn exile_until_permanents(&mut self, player: Player, count: u128, nonland: bool) {
        let filter = if nonland {
            crate::cards::LibrarySelectionFilter::NonlandPermanent
        } else {
            crate::cards::LibrarySelectionFilter::Permanent
        };
        let mut hits = Vec::new();
        while (hits.len() as u128) < count {
            let Some(top) = self.top_library_card(player) else {
                break;
            };
            let events = self.move_objects_raw(&[top], Zone::Exile);
            for event in &events {
                if event.moved
                    && event.destination == Zone::Exile
                    && self.library_selection_matches(filter, event.after.card, None)
                {
                    hits.push(event.after);
                }
            }
            self.finish_zone_events(&events, &[]);
            if !events.iter().any(|event| event.moved) {
                // A prevented move leaves the same top card in place.
                break;
            }
        }
        self.state.active_resolution_mut().milled = hits.into();
    }

    pub(super) fn exile_until_nonland_this_turn(&mut self, player: Player, cast_only: bool) {
        while let Some(top) = self.top_library_card(player) {
            let events = self.move_objects_raw(&[top], Zone::Exile);
            let nonland = events.iter().find(|event| {
                event.moved && event.destination == Zone::Exile && !event.before.card.is_land()
            });
            if let Some(event) = nonland
                && let Some(permission) = self.grant_exile_play_permission_with_expiry(
                    player,
                    event.after,
                    None,
                    ExilePlayExpiry::Turn(self.state.turn),
                )
            {
                permission.cast_only = cast_only;
            }
            self.finish_zone_events(&events, &[]);
            if nonland.is_some() || !events.iter().any(|event| event.moved) {
                break;
            }
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Each optional cost has separate active providers"
    )]
    pub(super) fn visit_taxed_exile_plays(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        casting_prohibited: bool,
        exile_zero: &[ObjectRef],
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let current = &self.state.objects[card as usize];
        if current.zone != Zone::Exile || !current.is_card() || !current.card.is_supported() {
            return false;
        }
        let object = self.object_ref(card);
        let mut offered = linear::IdSet::default();
        let mut offered_land = false;
        for permission in ability_evaluation::exile_permissions_for(self, card) {
            let Some(surcharge) = permission.play_surcharge else {
                continue;
            };
            if permission.object != object
                || permission.player != actor
                || !permission.expiry.active(self.state.turn)
                || !self.exile_permission_guard(permission)
            {
                continue;
            }
            if !offered_land && !permission.cast_only && sorcery {
                offered_land = true;
                if self.visit_permitted_exile_lands(
                    actor,
                    object,
                    LandPlayPermission::TaxedExile,
                    emit,
                ) {
                    return true;
                }
            }
            if !offered.insert(surcharge.get()) {
                continue;
            }
            if !casting_prohibited
                && !self.nonhand_cast_prohibited(actor)
                && self.visit_taxed_exile_casts(
                    actor,
                    object,
                    sorcery,
                    surcharge,
                    exile_zero,
                    cast_alternatives,
                    emit,
                )
            {
                return true;
            }
        }
        false
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Each optional cost has separate active providers"
    )]
    fn visit_taxed_exile_casts(
        &self,
        actor: Player,
        object: ObjectRef,
        sorcery: bool,
        surcharge: std::num::NonZeroU32,
        exile_zero: &[ObjectRef],
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let physical = self.state.objects[object.card as usize].card;
        for (face, definition) in
            CastFace::paid_choices(physical).map(|face| (face, face.definition(physical)))
        {
            let Some(definition) = definition.filter(|card| !card.is_land()) else {
                continue;
            };
            let free = self.filtered_free_cast_available(actor, definition)
                || self.turn_free_creature_available(actor, definition);
            let sneak = face == CastFace::Normal
                && self.state.active == actor
                && self.state.step == Step::Blockers
                && self.has_sneak_cost(actor, object.card);
            if self.visit_exile_zero_face(
                actor,
                object,
                face,
                sorcery,
                ExileZeroOrigin::Taxed { surcharge },
                exile_zero,
                emit,
            ) || self.visit_paid_cast_alternative_face(
                actor,
                object.card,
                face,
                sorcery,
                PaidCastOrigin::TaxedExile { surcharge },
                cast_alternatives,
                emit,
            ) {
                return true;
            }
            let methods = [
                Some(CastMethod::Normal),
                free.then_some(CastMethod::Free),
                sneak.then_some(CastMethod::Sneak),
            ];
            for method in methods.into_iter().flatten() {
                for flash_surcharge in [false, true] {
                    if flash_surcharge
                        && (method == CastMethod::Sneak || definition.flash_surcharge().is_none())
                    {
                        continue;
                    }
                    if self.permitted_cast_with_alternative(
                        actor,
                        object.card,
                        method,
                        face,
                        sorcery,
                        flash_surcharge,
                        None,
                        None,
                        None,
                        false,
                        cast_permissions::OriginAlternative {
                            exile_play_surcharge: surcharge.get(),
                            ..Default::default()
                        },
                    ) && emit(Action::AnnounceTaxedExile {
                        object,
                        face,
                        method,
                        flash_surcharge,
                        surcharge,
                    }) {
                        return true;
                    }
                }
            }
        }
        manifest::FaceDownCause::CAST_METHODS
            .into_iter()
            .any(|method| {
                self.face_down_cast_definition(object.card, method)
                    .is_some_and(|definition| {
                        (sorcery || self.cast_timing_granted(actor, object, definition))
                            && self.face_down_spell_fundable(
                                actor,
                                object.card,
                                definition,
                                surcharge.get(),
                            )
                            && emit(Action::AnnounceTaxedExile {
                                object,
                                face: CastFace::Normal,
                                method,
                                flash_surcharge: false,
                                surcharge,
                            })
                    })
            })
    }

    pub(super) fn configure_taxed_exile_cast(item: &mut SpellView, surcharge: u32) {
        let cast = item.cast.as_mut().or_rollback("taxed exile cast");
        cast.exile_play_surcharge = surcharge;
        // Separate permissions cannot lend terms to the route being used.
        cast.spend_any_mana = false;
        cast.exile_on_graveyard = false;
        cast.stash_origin = false;
    }

    pub(super) fn start_taxed_exile_cast(
        &mut self,
        actor: Player,
        object: ObjectRef,
        face: CastFace,
        method: CastMethod,
        flash_surcharge: bool,
        surcharge: std::num::NonZeroU32,
    ) {
        let mut item = if method.is_face_down() {
            self.cast_face_down_item(actor, object.card, method)
        } else {
            self.cast_item(actor, object.card, [0; 6])
        };
        self.set_cast_face(&mut item, face);
        let cast = item.cast.as_mut().or_rollback("taxed exile cast");
        cast.method = method;
        cast.flash_surcharge = flash_surcharge;
        if method == CastMethod::Sneak {
            Self::configure_sneak(&mut item);
        } else if method == CastMethod::Free
            && item.source.or_rollback("object source").card.x_symbols() > 0
        {
            item.x = Some(0);
        }
        Self::configure_taxed_exile_cast(&mut item, surcharge.get());
        self.open_payment_announcement(item, Counters::default(), None);
    }

    pub(super) fn exile_until_source_leaves(&mut self, item: &SpellView, follow_up: ExileFollowUp) {
        let source = item.source.map(|source| source.object);
        // Take the old set before creating any links for this resolution.
        let prior = if follow_up == ExileFollowUp::RememberPrior {
            self.state
                .exile_links
                .iter()
                .filter(|link| {
                    Some(link.source) == source
                        && link.ability_origin == item.source_ability_origin
                        && link.return_zone == Zone::Battlefield
                })
                .map(|link| link.exiled)
                .collect()
        } else {
            Default::default()
        };
        let objects: Vec<_> = item
            .targets
            .iter()
            .copied()
            .filter(|&bound| self.same_target_object(bound))
            .filter_map(|bound| bound.object)
            .collect();
        let events = source.and_then(|source| {
            self.link_exiled_objects(source, &objects, item.source_ability_origin)
        });
        let moved = events.as_deref().unwrap_or_default();
        // A departure during zone-event processing must see both kinds of link.
        if let Some(events) = &events {
            match follow_up {
                ExileFollowUp::ReturnTrigger(ability) => {
                    self.watch_linked_exile_returns(item, ability, events)
                }
                ExileFollowUp::Link(link) => {
                    self.remember_ability_linked_exile_events(item, link, events)
                }
                _ => {}
            }
            self.finish_zone_events(events, &[]);
        }

        let mut exiled = moved
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile);
        let creature = |event: &ZoneChange| {
            event.before.zone == Zone::Battlefield && event.before.is_creature()
        };
        match follow_up {
            ExileFollowUp::RememberResult => {
                self.state.active_resolution_mut().milled = exiled
                    .filter(|event| event.was_card)
                    .flat_map(ZoneChange::objects_after)
                    .collect();
            }
            ExileFollowUp::RememberPrior => {
                self.state.active_resolution_mut().milled = if exiled.any(creature) {
                    prior
                } else {
                    Default::default()
                };
            }
            ExileFollowUp::CountPowerAtMost(maximum) => {
                let count = exiled
                    .filter(|event| creature(event) && event.before.power <= i128::from(maximum))
                    .count();
                self.state.active_resolution_mut().moved_count =
                    Some(count.try_into().capacity("exiled creature count exhausted"));
            }
            ExileFollowUp::None | ExileFollowUp::Link(_) | ExileFollowUp::ReturnTrigger(_) => {}
        }
    }

    /// A non-target hand choice and an ordinary bound target share the same exact
    /// movement/link transaction. Only an actual arrival in exile creates a link.
    #[cfg(feature = "test-support")]
    pub(super) fn exile_objects_until_source_leaves(
        &mut self,
        source: ObjectRef,
        objects: &[ObjectRef],
    ) {
        self.exile_objects_until_source_leaves_origin(
            source,
            objects,
            self.copy_ability_origin(source),
        );
    }
    pub(super) fn exile_objects_until_source_leaves_origin(
        &mut self,
        source: ObjectRef,
        objects: &[ObjectRef],
        ability_origin: Option<u64>,
    ) -> Vec<ZoneChange> {
        let Some(events) = self.link_exiled_objects(source, objects, ability_origin) else {
            return Vec::new();
        };
        self.finish_zone_events(&events, &[]);
        events
    }

    /// Phasing preserves both the battlefield incarnation and the unexpired one-shot return.
    pub(super) fn has_not_left_battlefield(&self, source: ObjectRef) -> bool {
        self.object_ref(source.card) == source
            && matches!(
                self.state.objects[source.card as usize].zone,
                Zone::Battlefield | Zone::PhasedOut
            )
    }

    fn link_exiled_objects(
        &mut self,
        source: ObjectRef,
        objects: &[ObjectRef],
        ability_origin: Option<u64>,
    ) -> Option<Vec<ZoneChange>> {
        if !self.has_not_left_battlefield(source) {
            return None;
        }
        let ids: Vec<_> = objects
            .iter()
            .filter(|r| self.object_ref(r.card) == **r)
            .map(|r| r.card)
            .collect();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                self.state
                    .exile_links
                    .extend(event.objects_after().map(|exiled| ExileLink {
                        ability_origin,
                        source,
                        exiled,
                        return_zone: event.before.zone,
                    }));
            }
        }
        Some(events)
    }

    pub(super) fn exile_creature_cards_from_battlefield_this_turn(&mut self) {
        let Some(arrivals) = self.state.battlefield_graveyard_entries.as_ref() else {
            return;
        };
        let ids: Vec<_> = arrivals
            .iter()
            .filter(|&&reference| {
                let id = reference.card;
                let object = &self.state.objects[id as usize];
                object.zone == Zone::Graveyard
                    && object.is_card()
                    && self.object_ref(id) == reference
                    && self.is_creature(id)
            })
            .map(|reference| reference.card)
            .collect();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn exile_graveyard_creatures_until_source_leaves(
        &mut self,
        item: &SpellView,
        maximum_mana_value: u64,
    ) {
        let Some(source) = item.source else {
            return;
        };
        let objects: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.owner == item.controller
                    && object.zone == Zone::Graveyard
                    && object.is_card()
                    && self.is_creature(id)
                    && self.object_mana_value(id) <= maximum_mana_value)
                    .then(|| self.object_ref(id))
            })
            .collect();
        let Some(events) =
            self.link_exiled_objects(source.object, &objects, item.source_ability_origin)
        else {
            return;
        };
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                for exiled in event.objects_after() {
                    self.link_exile_with_cohort(
                        source.object,
                        item.source_ability_origin,
                        item.linked_activation_cohort(),
                        exiled,
                    );
                }
            }
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn linked_exile_to_graveyard_tokens(&mut self, item: &SpellView, token: Card) {
        let Some(source) = item.source else {
            return;
        };
        let ids = self
            .state
            .exile_links
            .iter()
            .filter(|link| {
                link.source == source.object
                    && link.ability_origin == item.source_ability_origin
                    && self.object_ref(link.exiled.card) == link.exiled
                    && self.state.objects[link.exiled.card as usize].zone == Zone::Exile
                    && self.state.objects[link.exiled.card as usize].is_card()
            })
            .map(|link| link.exiled.card)
            .collect::<Vec<_>>();
        let events = self.move_objects_raw(&ids, Zone::Graveyard);
        let count = events
            .iter()
            .filter(|e| e.moved && e.destination == Zone::Graveyard)
            .count();
        self.finish_zone_events(&events, &[]);
        if count > 0 {
            self.create_tokens(item.controller, token, count as u128, false);
        }
    }

    pub(super) fn finish_zone_events(
        &mut self,
        events: &[ZoneChange],
        death_sources: &[ObjectView],
    ) {
        self.finish_zone_events_with_craft(events, death_sources, None);
    }

    /// The directly paid source/material clauses own their announcement outside
    /// State until payment is committed. Mana-payment frames remain discoverable.
    pub(super) fn finish_zone_events_with_craft(
        &mut self,
        events: &[ZoneChange],
        death_sources: &[ObjectView],
        craft_payer: Option<Player>,
    ) {
        self.finish_zone_events_caused_by(
            events,
            death_sources,
            craft_payer,
            self.resolving_cause_colors(),
        );
    }

    pub(super) fn finish_zone_events_caused_by(
        &mut self,
        events: &[ZoneChange],
        death_sources: &[ObjectView],
        craft_payer: Option<Player>,
        cause_spell_colors: u8,
    ) {
        self.remember_affected_creatures_departing(events);
        self.refresh_continuous_designations();
        self.advance_source_prevention_permanents(events);
        for event in events {
            if event.moved
                && let Some(player) = event.sacrificed_by
            {
                if event.before.kinds & 16 != 0 {
                    self.record_artifact_sacrifice(player, event.before.has_subtype("Clue"));
                }
                let player = &mut self.state.players[player.index()];
                player.food_sacrificed_this_turn |= event.before.has_subtype("Food");
                let count = &mut player.permanents_sacrificed_this_turn;
                *count = count
                    .checked_add(1)
                    .capacity("permanent sacrifice history exhausted");
            }
            if event.moved
                && event.before.zone == Zone::Battlefield
                && event.destination == Zone::Exile
                && let Some(actor) = craft_payer.or_else(|| self.active_craft_payment_actor())
            {
                self.craft_exile_triggers(event, actor);
            }
        }
        if events
            .iter()
            .any(|event| event.moved && event.before.zone == Zone::Battlefield)
        {
            self.prune_source_bound_copies();
        }
        // Every member has moved before a gain consults live replacement providers.
        // Keep one gain event per actual linked exile, even for the same controller.
        for (player, amount) in events.iter().filter_map(|event| event.linked_exile_life) {
            let gain = self.plan_life_gain(player, i128::from(amount));
            self.commit_life_gain_plan_caused_by(player, &gain, cause_spell_colors);
        }
        self.queue_earthbend_returns(events);
        self.record_entry_turn_facts(events);
        self.remember_opposing_face_down_creatures();
        self.record_creature_entry_history(events);
        self.queue_manifest_deaths(events);
        self.battlefield_departure_batch_triggers(events);
        self.creature_death_turn_callbacks(events);
        self.creatures_damaged_by_delayed_subjects_died(events);
        self.self_library_graveyard_triggers(events);
        self.card_arrivals_in_graveyard(events);
        self.creatures_exiled_batch_triggers(events);
        // Static sources are already registered for every member of the batch.
        let entry_rules = if events
            .iter()
            .any(|event| event.moved && event.destination == Zone::Battlefield)
        {
            self.entry_trigger_rules(events)
        } else {
            entry_batch_triggers::EntryTriggerRules::default()
        };
        for event in events {
            if event.moved
                && event.destination == Zone::Battlefield
                && self
                    .copiable_recipe(event.after)
                    .definition
                    .enters_prepared()
                && self.printed_abilities_available(event.after.card)
            {
                self.prepare_permanent(event.after);
            }
        }
        let sources = self.entry_trigger_sources(events);
        self.graveyard_departure_triggers(events, &entry_rules, &sources);
        self.returned_hand_triggers(events);
        let first_batch_trigger = self.state.pending_triggers.len();
        self.batch_entry_triggers(events, &sources, &entry_rules);
        self.observe_entry_triggers(first_batch_trigger, &sources);
        for event in events {
            self.queue_room_entry_unlock(event);
        }
        // Fresh tokens without counters share one post-entry battlefield.
        // Mixed moves, redirects and counter placements can change facts
        // observed by a later trigger, so keep their individual live reads.
        let token_views: Vec<_> = if events.len() > 1
            && events.iter().all(|event| {
                event.token_created
                    && event.moved
                    && event.before.zone == Zone::Outside
                    && event.destination == Zone::Battlefield
                    && self.on_battlefield(event.after.card)
                    && self.object_ref(event.after.card) == event.after
                    && !self.counter_amounts(event.after.card).has_any()
            }) {
            ability_evaluation::during_visit(self, || {
                let query = self.characteristic_query().with_contributor_index();
                events
                    .iter()
                    .map(|e| query.object_view(e.after.card))
                    .collect()
            })
        } else {
            Vec::new()
        };
        // One trigger per observing source for the entire simultaneous entry event.
        let mut token_entered = [Vec::new(), Vec::new()];
        let mut exile_creatures = Vec::new();
        for (index, event) in events.iter().enumerate() {
            if event.moved && event.destination == Zone::Battlefield {
                let live;
                let entered = match token_views.get(index) {
                    Some(view) => view,
                    None => {
                        live = self.object_view(event.after.card);
                        &live
                    }
                };
                if let Some(recipient) = entered.attached_to {
                    self.self_attachment_triggers(entered.reference, recipient);
                    self.aura_attachment_triggers(entered, recipient, &sources);
                }
                if entry_rules.suppresses_entrant(entered) {
                    continue;
                }
                if entered.is_token() {
                    token_entered[entered.controller.index()].push(entered.reference);
                } else if entered.is_creature()
                    && (event.before.zone == Zone::Exile || event.cast_origin == Some(Zone::Exile))
                {
                    exile_creatures.push(entered.reference);
                }
            }
        }
        let first_token_trigger = self.state.pending_triggers.len();
        for source in &sources {
            let tokens = &token_entered[source.controller.index()];
            let opponent_tokens = &token_entered[source.controller.other().index()];
            if source.zone != Zone::Battlefield
                || entry_rules.suppresses_source(source)
                || (tokens.is_empty() && opponent_tokens.is_empty() && exile_creatures.is_empty())
            {
                continue;
            }
            for (index, ability) in source.trigger_templates() {
                let entrants = match ability.condition.event() {
                    TriggerCondition::TokensEnterYou => tokens,
                    TriggerCondition::TokensEnterOpponent => {
                        self.queue_entry_copy_trigger(source, index, opponent_tokens, &entry_rules);
                        continue;
                    }
                    TriggerCondition::NontokenCreaturesEnterFromExile => &exile_creatures,
                    _ => continue,
                };
                if !entrants.is_empty() && self.queue_trigger(source, index) {
                    self.add_entry_trigger_multiplicity(source, entrants, &entry_rules);
                    self.state
                        .pending_trigger_mut()
                        .refer_objects(entrants.iter().copied());
                }
            }
        }
        self.observe_entry_triggers(first_token_trigger, &sources);
        // A simultaneous batch of arrivals has a single post-entry battlefield.
        // The following callbacks only queue abilities and record event history.
        let mut entry_counts = (events.len() > 1
            && events.iter().all(|event| {
                !event.moved
                    || (event.destination == Zone::Battlefield
                        && event.before.zone != Zone::Battlefield)
            }))
        .then(steps::EntrySubtypeCounts::default);
        let mut token_views = token_views.into_iter();
        for event in events {
            // These zones are public in the supported rules subset (all exile
            // is face up). Preserve the exact new hand incarnation for both
            // observers; library draws and private searches reveal nothing.
            if event.moved
                && event.destination == Zone::Hand
                && matches!(
                    event.before.zone,
                    Zone::Battlefield | Zone::Graveyard | Zone::Stack | Zone::Exile
                )
                && (event.before.zone != Zone::Exile
                    || !self.exiled_face_down(event.before.reference))
                && event.was_card
            {
                for arrival in event.objects_after() {
                    if self.object_ref(arrival.card) == arrival
                        && self.state.objects[arrival.card as usize].zone == Zone::Hand
                    {
                        self.remember_public_hand(arrival);
                    }
                }
            }
            self.zone_triggers(
                event,
                death_sources,
                &sources,
                &entry_rules,
                entry_counts.as_mut(),
                token_views.next(),
            );
            if event.moved && event.destination == Zone::Battlefield {
                if self
                    .state
                    .combat_rules
                    .as_ref()
                    .is_some_and(|rules| !rules.turn_callbacks.is_empty())
                {
                    let entrant = self.object_view(event.after.card);
                    if !entry_rules.suppresses_entrant(&entrant) {
                        let first = self.state.pending_triggers.len();
                        self.entry_turn_callbacks(entrant.kinds, entrant.controller, event.after);
                        self.observe_entry_triggers(first, &sources);
                    }
                }
                // Entering with counters is a placement event on every entry path,
                // including raw returns and tokens, exactly once after the whole batch.
                let placed_by = event
                    .entry_counter_player
                    .or_rollback("battlefield entry controller");
                let counters = self.counter_amounts(event.after.card).to_owned();
                // A successful true zone entry has a fresh exact incarnation.
                let other = event.tribute_paid_counters();
                if other == 0 {
                    self.controlled_creature_counter_events(
                        std::iter::once((event.after, &counters, placed_by)),
                        true,
                    );
                } else {
                    let placements: Vec<_> = event.entry_placements(counters.clone()).collect();
                    self.controlled_creature_counter_events(
                        placements
                            .iter()
                            .map(|(object, amount, player)| (*object, amount, *player)),
                        true,
                    );
                }
                for kind in CounterKind::ALL {
                    let tribute = if kind == CounterKind::PlusOne {
                        other
                    } else {
                        0
                    };
                    self.observe_counter_kind(
                        event.after,
                        kind,
                        counters.get(kind),
                        placed_by,
                        tribute,
                    );
                }
                self.lore_counters_added(event.after, 0);
            }
        }
        if self.has_counter_batch_observers() {
            let placements: Vec<_> = events
                .iter()
                .filter(|event| event.moved && event.destination == Zone::Battlefield)
                .flat_map(|event| {
                    event.entry_placements(self.counter_amounts(event.after.card).to_owned())
                })
                .collect();
            self.counter_batch_added(
                placements
                    .iter()
                    .map(|(object, amount, player)| (*object, amount, *player)),
                [None; 2],
            );
        }
        for event in events {
            if event.moved && event.before.zone == Zone::Battlefield {
                self.end_source_bound_exile_permissions(event.before.reference);
            }
        }
        self.prune_linked_exiles();
        self.discard_linked_exile_return_watches(events);
        self.bind_first_public_source_moves(events);
        self.sync_bound_faces();
        // Complete the replacement before the resolving program, payment or
        // state-based action can continue. No trigger goes on the stack for it.
        let mut tokens = events
            .iter()
            .filter_map(|event| event.replacement_token.as_ref())
            .peekable();
        let creates_tokens = tokens.peek().is_some();
        if let Some((_, _, sources)) = tokens.peek() {
            let sources = sources.clone();
            let groups: Vec<_> = tokens.map(|(player, token, _)| (*player, *token)).collect();
            self.create_death_replacement_tokens(&groups, sources);
        }
        if self.state.exile_links.is_empty()
            || !events
                .iter()
                .any(|event| event.moved && event.before.zone == Zone::Battlefield)
        {
            return;
        }
        let mut returning = Vec::new();
        // Charge the link inventory once, keeping the existing swap order.
        let mut links: Vec<_> = std::mem::take(&mut self.state.exile_links).into();
        let mut index = 0;
        while index < links.len() {
            let link = links[index];
            let valid = self.object_ref(link.exiled.card) == link.exiled
                && self.state.objects[link.exiled.card as usize].zone == Zone::Exile;
            if valid && self.has_not_left_battlefield(link.source) {
                index += 1;
            } else {
                links.swap_remove(index);
                if valid && !self.state.objects[link.exiled.card as usize].is_token() {
                    returning.push(link);
                }
            }
        }
        self.state.exile_links = links.into();
        if returning.is_empty() {
            return;
        }
        if auto_tap::limits::active() {
            auto_tap::limits::hand_off();
        }
        // Ending exile follows the whole departure event. In particular, the
        // returning permanents cannot modify or observe its replacement tokens.
        if creates_tokens && let Some(state) = self.state.replacements.as_mut() {
            state.defer_linked_exile_returns(returning);
            return;
        }
        self.return_linked_exiles(&returning);
    }

    pub(super) fn return_linked_exiles(&mut self, returning: &[ExileLink]) {
        // A suspended replacement may have changed the battlefield. Recheck
        // the exact exiled incarnations and build one simultaneous entry now.
        let query = self.characteristic_query();
        let moves: Vec<_> = returning
            .iter()
            .filter(|link| {
                self.object_ref(link.exiled.card) == link.exiled
                    && self.state.objects[link.exiled.card as usize].zone == Zone::Exile
            })
            .map(|link| {
                entries::EntryMove::from_view(
                    query.object_view(link.exiled.card),
                    link.return_zone,
                    false,
                )
            })
            .collect();
        let triggers = self.take_linked_exile_return_triggers(returning);
        if !moves.is_empty() {
            self.stage_linked_exile_returns(moves, triggers);
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn configure_exile_free_cast(item: &mut SpellView, flash_surcharge: bool) {
        let cast = item.cast.as_mut().or_rollback("cast record");
        cast.method = CastMethod::Free;
        cast.flash_surcharge = flash_surcharge;
        cast.spend_any_mana = false;
        cast.exile_on_graveyard = false;
        cast.bottom_on_graveyard = false;
        cast.stash_origin = false;
        if item
            .source
            .or_rollback("cast spell has source")
            .card
            .x_symbols()
            > 0
        {
            item.x = Some(0);
        }
    }
    pub(super) fn has_exile_free_permission(&self, player: Player, card: CardId) -> bool {
        self.exile_free_permissions(player, card).next().is_some()
    }
    fn exile_free_permissions(
        &self,
        player: Player,
        card: CardId,
    ) -> impl Iterator<Item = &ExilePlayPermission> {
        let object = self.object_ref(card);
        let in_exile = self.state.objects[card as usize].zone == Zone::Exile;
        ability_evaluation::exile_permissions_for(self, card)
            .iter()
            .filter(move |p| {
                in_exile
                    && (p.without_paying_mana_cost || p.free_cast_subtype.is_some())
                    && p.player == player
                    && p.object == object
                    && p.expiry.active(self.state.turn)
                    && self.exile_permission_guard(p)
            })
    }
    pub(super) fn grant_exile_free_permission(&mut self, player: Player, object: ObjectRef) {
        self.grant_exile_free_permission_with_expiry(
            player,
            object,
            ExilePlayExpiry::WhileExiled,
            FreeExileAccess::Cast,
            false,
        );
    }
    pub(super) fn grant_exile_free_permission_until_end(
        &mut self,
        player: Player,
        object: ObjectRef,
    ) {
        self.grant_exile_free_permission_with_expiry(
            player,
            object,
            ExilePlayExpiry::Turn(self.state.turn),
            FreeExileAccess::Cast,
            false,
        );
    }
    pub(super) fn grant_exiled_target_free_cast_with_bottom_replacement(
        &mut self,
        item: &SpellView,
    ) {
        for target in &item.targets {
            if let Some(object) = target.object
                && self.same_target_object(*target)
            {
                self.grant_exile_free_permission_with_expiry(
                    item.controller,
                    object,
                    ExilePlayExpiry::Turn(self.state.turn),
                    FreeExileAccess::Cast,
                    true,
                );
            }
        }
    }

    fn grant_exile_free_permission_with_expiry(
        &mut self,
        player: Player,
        object: ObjectRef,
        expiry: ExilePlayExpiry,
        access: FreeExileAccess,
        bottom_on_graveyard: bool,
    ) {
        if self.object_ref(object.card) != object
            || self.state.objects[object.card as usize].zone != Zone::Exile
            || self.state.objects[object.card as usize].is_token()
        {
            return;
        }
        if let Some(existing) = self.state.exile_permissions.iter_mut().find(|p| {
            p.object == object
                && p.player == player
                && p.without_paying_mana_cost
                && p.expiry == expiry
                && p.bottom_on_graveyard == bottom_on_graveyard
        }) {
            existing.cast_only &= access != FreeExileAccess::Play;
            existing.free_cast_noncreature_only &= access == FreeExileAccess::CastNoncreature;
            return;
        }
        if let Some(permission) =
            self.grant_exile_play_permission_with_expiry(player, object, None, expiry)
        {
            permission.without_paying_mana_cost = true;
            permission.bottom_on_graveyard = bottom_on_graveyard;
            permission.cast_only = access != FreeExileAccess::Play;
            permission.free_cast_noncreature_only = access == FreeExileAccess::CastNoncreature;
        }
    }
    pub(super) fn visit_exile_free_casts(
        &self,
        player: Player,
        card: CardId,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if !self.has_exile_free_permission(player, card)
            || self.state.objects[card as usize].is_token()
        {
            return false;
        }
        for face in CastFace::choices(self.state.objects[card as usize].card) {
            let physical = self.state.objects[card as usize].card;
            let Some(definition) = face.definition(physical) else {
                continue;
            };
            if definition.is_land() {
                continue;
            }
            let mut routes = [false; 2];
            for permission in self.exile_free_permissions(player, card) {
                if permission.free_cast_noncreature_only
                    && !self.proposed_spell_matches(
                        player,
                        permission.object,
                        definition,
                        crate::cards::CastFilter::Noncreature,
                    )
                {
                    continue;
                }
                if permission.without_paying_mana_cost
                    || permission.free_cast_subtype.is_some_and(|subtype| {
                        subtypes::spell_subtypes(
                            self,
                            player,
                            definition,
                            GrantedSubtypes::default(),
                        )
                        .has(definition, subtype)
                    })
                {
                    routes[usize::from(permission.bottom_on_graveyard)] = true;
                }
            }
            for flash_surcharge in [false, true] {
                if (routes[0] || routes[1])
                    && self.permitted_exile_free_cast_available(
                        player,
                        card,
                        face,
                        sorcery,
                        flash_surcharge,
                    )
                {
                    if routes[0]
                        && emit(Action::AnnounceExileFree {
                            card,
                            face,
                            flash_surcharge,
                        })
                    {
                        return true;
                    }
                    if routes[1]
                        && emit(Action::AnnounceExileFreeWithBottomReplacement {
                            card,
                            face,
                            flash_surcharge,
                        })
                    {
                        return true;
                    }
                }
            }
        }
        false
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn exile_permission_guard(&self, permission: &ExilePlayPermission) -> bool {
        if let ExilePlayExpiry::WhileExiledAfterAttackingWithSubtype(subtype) = permission.expiry {
            return self.declared_subtype_attackers(permission.player, subtype) > 0;
        }
        if permission.expiry == ExilePlayExpiry::WhileExiledAfterCastingSpell {
            return self.state.players[permission.player.index()].spells_cast_this_turn > 0;
        }
        if permission.expiry == ExilePlayExpiry::WhileSourceEmblem {
            return permission.source.is_some_and(|source| {
                self.linked_exile_emblem_controller(source) == Some(permission.player)
            });
        }
        if permission.expiry == ExilePlayExpiry::SourceLoreTurns {
            return permission.source.is_some_and(|source| {
                counter_placement_history::lore_placed(
                    &self.state.counter_placement_history,
                    source,
                    permission.player,
                )
            });
        }
        if permission.source.is_some_and(|source| {
            self.object_ref(source.card) != source
                || !self.on_battlefield(source.card)
                || self.state.objects[source.card as usize].controller != permission.player
        }) {
            return false;
        }
        permission.requires_subtype.is_none_or(|subtype| {
            // All rows with this guard share one count in the current visit.
            // A kind restriction and the subtype must hold on the same object.
            let filter = crate::cards::CountFilter {
                subtype: Some(subtype),
                ..crate::cards::CountFilter::controlled(
                    permission
                        .provider_kinds
                        .map_or(0, std::num::NonZeroU16::get),
                )
            };
            self.count_filter_in_world(self, filter, permission.object, permission.player) > 0
        })
    }
    pub(super) fn exile_opponent_top_face_down_play_x(&mut self, item: &SpellView) {
        if item.source.is_none() {
            return;
        }
        let Some(opponent) = item.targets.iter().find_map(|target| match target.target {
            Target::Player(player) => Some(player),
            _ => None,
        }) else {
            return;
        };
        let ids = top_library_cards(self, opponent, u128::from(item.x.unwrap_or(0)));
        let events = self.move_objects_raw(&ids, Zone::Exile);
        for event in &events {
            if !event.moved || event.destination != Zone::Exile {
                continue;
            }
            self.grant_face_down_exile_play(event.after, &[item.controller], true);
        }
        self.group_face_down_exile_arrivals(&events);
        self.finish_zone_events(&events, &[]);
    }
    pub(super) fn exile_libraries_face_down(
        &mut self,
        players: impl Iterator<Item = Player>,
        keep: u16,
    ) {
        // Freeze the entire selection before planning any replacements.
        let cards: Vec<_> = players
            .flat_map(|player| {
                let count = self
                    .library_card_count(player)
                    .saturating_sub(usize::from(keep));
                top_library_cards(self, player, count as u128)
            })
            .collect();
        if cards.is_empty() {
            return;
        }
        let events = self.move_objects_raw(&cards, Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                self.remember_face_down_exile(event.after, 0, None);
            }
        }
        self.group_face_down_exile_arrivals(&events);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn exile_top_face_down_create_token(
        &mut self,
        item: &SpellView,
        token: Card,
        departure: u16,
    ) {
        let mut returning = None;
        if let Some(top) = self.top_library_card(item.controller) {
            let events = self.move_objects_raw(&[top], Zone::Exile);
            if let Some(event) = events
                .iter()
                .find(|event| event.moved && event.destination == Zone::Exile)
            {
                self.remember_face_down_exile(event.after, 1 << item.controller.index(), None);
                let mut link =
                    ReturnLinkView::from_event(event, item.controller, None, false, false);
                link.private = true;
                returning = Some(Box::new(link));
            }
            self.finish_zone_events(&events, &[]);
        }
        self.stage_described_tokens(
            item.controller,
            item.words(),
            token,
            1,
            false,
            replacements::TokenCompletion::WatchForPrivateExileReturn {
                item: Box::new(item.clone()),
                ability: departure,
                returning,
            },
        );
    }

    pub(super) fn exile_top_face_down_play(
        &mut self,
        item: &SpellView,
        amount: u16,
        subtype: &'static str,
    ) {
        if item.source.is_none() {
            return;
        }
        let ids = top_library_cards(self, item.controller, u128::from(amount));
        let events = self.move_objects_raw(&ids, Zone::Exile);
        for event in &events {
            if !event.moved || event.destination != Zone::Exile {
                continue;
            }
            // Look access belongs to the captured player, independently of the
            // source and the condition on future plays. Reuse exact hidden rows.
            self.remember_face_down_exile(event.after, 1 << item.controller.index(), None);
            if let Some(permission) = self.grant_exile_play_permission_with_expiry(
                item.controller,
                event.after,
                None,
                ExilePlayExpiry::WhileExiled,
            ) {
                permission.requires_subtype = Some(subtype);
            }
        }
        self.group_face_down_exile_arrivals(&events);
        self.finish_zone_events(&events, &[]);
    }
}

/// Re-evaluate the continuous permission in the live or speculative world.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn threshold_linked_source_available<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    linked: (ObjectRef, Option<u64>),
) -> bool {
    let (source, ability_origin) = linked;
    let object = world.object(source.card);
    object.zone == Zone::Battlefield
        && world.reference(source.card) == source
        && object.controller == player
        && world.ability_origin(source.card) == ability_origin
        && activations::graveyard_cards_at_least(world, player, 0, 7)
        && object.card.static_fragments().any(|fragment| {
            matches!(
                fragment,
                crate::cards::StaticAbilityFragment::CastLinkedExileAtThreshold
            )
        })
        && characteristic_query::CharacteristicQuery::in_world(world).continuous_fragment_available(
            source.card,
            |fragment| {
                matches!(
                    fragment,
                    crate::cards::StaticAbilityFragment::CastLinkedExileAtThreshold
                )
            },
        )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn configure_airbend_cast(item: &mut SpellView, flash_surcharge: bool) {
        let cast = item.cast.as_mut().or_rollback("cast information");
        cast.method = CastMethod::Airbend;
        cast.flash_surcharge = flash_surcharge;
        cast.spend_any_mana = false;
        cast.exile_on_graveyard = false;
        cast.stash_origin = false;
        if item.source.or_rollback("cast source").card.x_symbols() > 0 {
            item.x = Some(0);
        }
    }
    pub(super) fn has_airbend_permission(&self, player: Player, card: CardId) -> bool {
        self.state.objects[card as usize].zone == Zone::Exile
            && ability_evaluation::exile_permissions_for(self, card)
                .iter()
                .any(|row| {
                    row.airbend
                        && row.player == player
                        && row.object == self.object_ref(card)
                        && row.expiry.active(self.state.turn)
                        && self.exile_permission_guard(row)
                })
    }
    pub(super) fn grant_linked_waterbend_cast(&mut self, item: &SpellView, object: ObjectRef) {
        let Some(source) = item.source else {
            return;
        };
        self.link_exile_with_cohort(
            source.object,
            item.source_ability_origin,
            item.linked_activation_cohort(),
            object,
        );
        if !self.on_battlefield(source.id)
            || self.object_ref(source.id) != source.object
            || self.state.objects[source.id as usize].controller != item.controller
        {
            return;
        }
        if let Some(permission) = self.grant_exile_play_permission_with_expiry(
            item.controller,
            object,
            Some(source.object),
            ExilePlayExpiry::WhileExiled,
        ) {
            permission.cast_only = true;
            permission.waterbend = true;
        }
    }
    fn linked_waterbend_cost(
        &self,
        player: Player,
        object: ObjectRef,
        source: ObjectRef,
    ) -> Option<ManaCost> {
        let card = self.state.objects.get(object.card as usize)?;
        if self.state.active != player
            || card.zone != Zone::Exile
            || self.object_ref(object.card) != object
            || !card.is_card()
            || self.exiled_face_down(object)
            || !ability_evaluation::exile_permissions_for(self, object.card)
                .iter()
                .any(|permission| {
                    permission.waterbend
                        && permission.player == player
                        && permission.object == object
                        && permission.source == Some(source)
                        && self.exile_permission_guard(permission)
                })
        {
            return None;
        }
        u32::try_from(self.object_mana_value(object.card))
            .ok()
            .map(waterbend::generic_cost)
    }
    pub(super) fn configure_linked_waterbend_cast(item: &mut SpellView, flash_surcharge: bool) {
        let cast = item.cast.as_mut().or_rollback("cast information");
        cast.method = CastMethod::LinkedExileWaterbend;
        cast.flash_surcharge = flash_surcharge;
        Self::configure_linked_paid_cast(item, None);
        if item.source.or_rollback("cast source").card.x_symbols() > 0 {
            item.x = Some(0);
        }
    }
    pub(super) fn visit_linked_waterbend_casts(
        &self,
        player: Player,
        card: CardId,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if self.state.active != player {
            return false;
        }
        let object = self.object_ref(card);
        let physical = self.state.objects[card as usize].card;
        ability_evaluation::exile_permissions_for(self, card)
            .iter()
            .filter_map(|permission| {
                (permission.waterbend && permission.object == object && permission.player == player)
                    .then_some(permission.source)
                    .flatten()
            })
            .any(|source| {
                let Some(base) = self.linked_waterbend_cost(player, object, source) else {
                    return false;
                };
                CastFace::choices(physical).any(|face| {
                    if !face.definition(physical).is_some_and(|definition| {
                        !definition.is_land() && !matches!(definition.effect(), Effect::Unsupported)
                    }) {
                        return false;
                    }
                    [false, true].into_iter().any(|flash_surcharge| {
                        self.permitted_cast_with_alternative(
                            player,
                            card,
                            CastMethod::LinkedExileWaterbend,
                            face,
                            sorcery,
                            flash_surcharge,
                            None,
                            None,
                            None,
                            false,
                            cast_permissions::OriginAlternative {
                                mana_base: Some(base),
                                ..Default::default()
                            },
                        ) && emit(Action::AnnounceLinkedWaterbend {
                            object,
                            source,
                            face,
                            flash_surcharge,
                        })
                    })
                })
            })
    }
    pub(super) fn start_linked_waterbend_cast(
        &mut self,
        player: Player,
        object: ObjectRef,
        source: ObjectRef,
        face: CastFace,
        flash_surcharge: bool,
    ) {
        let base = self
            .linked_waterbend_cost(player, object, source)
            .or_rollback("approved linked waterbend permission");
        let mut item = self.cast_item(player, object.card, [0; 6]);
        self.set_cast_face(&mut item, face);
        self.select_linked_paid_cast(&mut item, None);
        Self::configure_linked_waterbend_cast(&mut item, flash_surcharge);
        self.open_payment_announcement_configured(item, Counters::default(), None, None, |a| {
            a.origin_alternative_cost = Some(base);
        });
    }
    pub(super) fn grant_airbend_permission(&mut self, player: Player, object: ObjectRef) {
        if self.object_ref(object.card) != object
            || self.state.objects[object.card as usize].zone != Zone::Exile
            || self.state.objects[object.card as usize].is_token()
            || self.state.objects[object.card as usize].is_spell_copy()
        {
            return;
        }
        if self.has_airbend_permission(player, object.card) {
            return;
        }
        if let Some(permission) = self.grant_exile_play_permission_with_expiry(
            player,
            object,
            None,
            ExilePlayExpiry::WhileExiled,
        ) {
            permission.cast_only = true;
            permission.airbend = true;
        }
    }
    pub(super) fn visit_airbend_casts(
        &self,
        player: Player,
        card: CardId,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if !self.has_airbend_permission(player, card)
            || self.state.objects[card as usize].is_token()
        {
            return false;
        }
        let physical = self.state.objects[card as usize].card;
        for face in CastFace::choices(self.state.objects[card as usize].card) {
            let definition = face.definition(physical);
            if !definition.is_some_and(|d| !d.is_land()) {
                continue;
            }
            for flash_surcharge in [false, true] {
                if self.permitted_cast_available(
                    player,
                    card,
                    CastMethod::Airbend,
                    face,
                    sorcery,
                    flash_surcharge,
                ) && emit(Action::AnnounceAirbend {
                    card,
                    face,
                    flash_surcharge,
                }) {
                    return true;
                }
            }
        }
        false
    }
}
