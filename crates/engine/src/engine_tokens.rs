//! Fixed token creation batches and snapshot-owned reusable object slots.
use super::ability_world::CharacteristicWorld;
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn controlled_token_ids(&self, player: Player) -> impl Iterator<Item = CardId> + '_ {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter_map(move |(id, object)| {
                (object.zone == Zone::Battlefield
                    && object.controller == player
                    && object.is_token())
                .then_some(id as CardId)
            })
    }

    pub(super) fn create_tokens(
        &mut self,
        controller: Player,
        token: Card,
        amount: u128,
        tapped: bool,
    ) {
        self.stage_token_creation(
            controller,
            token,
            amount,
            tapped,
            replacements::TokenCompletion::None,
        );
    }
    #[allow(clippy::too_many_arguments)] // Optional capture avoids allocating refs for ordinary token batches.
    pub(super) fn create_token_batch_capture(
        &mut self,
        controller: Player,
        token: Card,
        amount: u128,
        tapped: bool,
        defenders: Option<&[CombatDefender]>,
        capture: bool,
    ) -> Vec<ObjectRef> {
        self.create_token_groups(
            controller,
            &[TokenGroupView {
                token,
                amount,
                tapped,
            }],
            defenders,
            capture,
        )
    }
    pub(super) fn create_token_groups(
        &mut self,
        controller: Player,
        groups: &[TokenGroupView],
        defenders: Option<&[CombatDefender]>,
        capture: bool,
    ) -> Vec<ObjectRef> {
        self.create_token_groups_attached(controller, groups, defenders, capture, None)
    }
    pub(super) fn create_token_groups_attached(
        &mut self,
        controller: Player,
        groups: &[TokenGroupView],
        defenders: Option<&[CombatDefender]>,
        capture: bool,
        attachment: Option<ObjectRef>,
    ) -> Vec<ObjectRef> {
        self.create_token_groups_bound(controller, groups, defenders, capture, attachment, None)
    }
    pub(super) fn create_token_groups_per_recipient(
        &mut self,
        controller: Player,
        groups: &[TokenGroupView],
        recipients: &[ObjectRef],
    ) -> Vec<ObjectRef> {
        assert!(recipients.len() <= groups.len());
        self.create_token_groups_bound(controller, groups, None, false, None, Some(recipients))
    }
    /// Ordinary fixed factories retain the direct, allocation-light entry path.
    /// Providers and intrinsic as-entry rules must instead use the same owned
    /// pre-entry transaction as physical cards and copy/sized tokens.
    pub(super) fn fixed_token_entries_required(&self, groups: &[TokenGroupView]) -> bool {
        !next_entry_copies::rows(self).is_empty()
            || self.uncast_creature_token_entry_exile_source().is_some()
            || groups.iter().any(|group| {
                let card = group.token;
                group.amount != 0
                    && (self.has_entry_counter_replacements(card)
                        || self.may_have_entry_keyword_choice(card, true)
                        || card.kind_mask() & crate::cards::BATTLE_KIND != 0
                            && (card.aura().is_some() || card.enchants_player())
                        || card.enters_counters().total() != 0
                        || !card.entry_counter_rules().is_empty()
                        || card.x_complement_entry_counters().is_some()
                        || card.x_entry_counters()
                        || card.entry_choice().is_some()
                        || card.enters_under_opponent_control()
                        || card.entry_copy().is_some()
                        || card.devour().is_some()
                        || card.has_graveyard_entry_exile()
                        || card.entry_processor().is_some()
                        || card.entry_tapped() != EntryTapped::Never)
            })
            || self.state.static_sources.iter().any(|&id| {
                let source = &self.state.objects[id as usize];
                source.zone == Zone::Battlefield
                    && (source.card.controlled_entry_untapped() != 0
                        || entry_tap::subtype_entry_tap_provider(self, id, None))
            })
    }
    #[allow(clippy::too_many_arguments)] // Bindings preserve the allocation-free ordinary token path.
    fn create_token_groups_bound(
        &mut self,
        controller: Player,
        groups: &[TokenGroupView],
        defenders: Option<&[CombatDefender]>,
        capture: bool,
        attachment: Option<ObjectRef>,
        recipients: Option<&[ObjectRef]>,
    ) -> Vec<ObjectRef> {
        let recipient = |index| {
            recipients
                .and_then(|r| r.get(index))
                .copied()
                .or(attachment)
        };
        // Keep original group indices when a recipient becomes stale. Replacement
        // additions have no recipient and must never slide into a removed slot.
        let valid: Option<Vec<bool>> = (attachment.is_some() || recipients.is_some()).then(|| {
            groups
                .iter()
                .enumerate()
                .map(|(index, group)| {
                    group.token.role().is_none()
                        || recipient(index)
                            .is_some_and(|r| self.aura_can_enchant(group.token, controller, r))
                })
                .collect()
        });
        let accepted = |index| valid.as_ref().is_none_or(|v| v[index]);
        let total = groups
            .iter()
            .enumerate()
            .filter(|(index, _)| accepted(*index))
            .try_fold(0u128, |n, (_, g)| {
                assert!(g.token.is_token(), "token instruction requires a factory");
                n.checked_add(g.amount)
            })
            .capacity("token quantity exhausted");
        let amount = usize::try_from(total).capacity("token count representation exhausted");
        let fresh = amount.saturating_sub(self.state.free_tokens.len());
        (self.state.objects.len() as u128)
            .checked_add(fresh as u128)
            .filter(|&end| end <= u128::from(CardId::MAX) + 1)
            .capacity("object slots exhausted");
        if amount == 0 {
            return Vec::new();
        }
        if let Some(d) = defenders {
            assert_eq!(d.len(), amount);
            self.state
                .attackers
                .try_reserve(amount)
                .capacity("attacking token allocation exhausted");
        }
        // Allocate every entrant outside the battlefield before freezing provider
        // effects. A provider created by this same batch cannot affect its siblings.
        if self.fixed_token_entries_required(groups) {
            let accepted_groups = groups
                .iter()
                .enumerate()
                .filter(|(index, _)| accepted(*index))
                .map(|(_, group)| *group)
                .collect::<Vec<_>>();
            let mut moves = self.allocate_copy_group_entries(
                controller,
                &accepted_groups,
                &legality_work::table(None, accepted_groups.len()),
            );
            let mut index = 0;
            for (group_index, group) in groups.iter().enumerate() {
                if !accepted(group_index) {
                    continue;
                }
                for _ in 0..group.amount {
                    let movement = &mut moves[index];
                    if group.token.role().is_some() {
                        movement.attachment = Some(
                            recipient(group_index)
                                .or_rollback("Role creation requires an attachment"),
                        );
                    }
                    movement.attacking = defenders.map(|defenders| defenders[index]);
                    index += 1;
                }
            }
            let created = if capture {
                moves
                    .iter()
                    .map(|movement| ObjectRef {
                        card: movement.before.id,
                        generation: movement
                            .before
                            .reference
                            .generation
                            .checked_add(1)
                            .capacity("object generation exhausted"),
                    })
                    .collect()
            } else {
                Vec::new()
            };
            self.stage_entries(moves, None);
            return created;
        }
        // Replacement effects inspect the pre-event battlefield once, before
        // any token in this simultaneous batch is installed as a new source.
        let timestamp = if (attachment.is_some() || recipients.is_some())
            && groups
                .iter()
                .enumerate()
                .any(|(index, g)| accepted(index) && g.token.role().is_some() && g.amount > 0)
        {
            Some(self.next_role_timestamp())
        } else {
            None
        };

        let mut events = Vec::new();
        events
            .try_reserve_exact(amount)
            .capacity("token batch allocation exhausted");
        self.state
            .objects
            .try_reserve(fresh)
            .capacity("object allocation exhausted");
        let mut index = 0;
        for (group_index, group) in groups.iter().enumerate() {
            if !accepted(group_index) {
                continue;
            }
            let attachment = recipient(group_index);
            let token = group.token;
            let tapped = group.tapped || self.external_entry_requires_tapped(token, controller);
            for _ in 0..group.amount {
                let (id, generation) = self.replay_frozen_mana_copy_slot().unwrap_or_else(|| {
                    match self.state.free_tokens.pop() {
                        Some(id) => {
                            let old = &self.state.objects[id as usize];
                            assert_eq!(old.zone, Zone::Outside);
                            assert!(old.is_token() || old.is_spell_copy());
                            (id, old.generation)
                        }
                        None => (
                            CardId::try_from(self.state.objects.len())
                                .capacity("object slots exhausted"),
                            0,
                        ),
                    }
                });
                self.record_cast_mana_allocation(id, generation);
                let object = Object {
                    card: token,
                    copy_kind: CopyKind::None,
                    owner: controller,
                    controller,
                    zone: Zone::Outside,
                    generation,
                    phased_out_under: None,
                    phased_out_indirectly: false,
                    tapped: false,
                    summoning_sick: false,
                    flashback: false,
                    entered_from_cast_spell: false,
                    entered_kicked: false,
                    cast_marker: None,
                    damage: 0,
                    damaged_this_turn: false,
                    damage_dealt_this_turn: DamageDealtThisTurn::None,
                    targeted_this_turn_by: 0,
                    exerted_this_turn: false,
                    incarnation_history: IncarnationHistory::EMPTY,
                    deathtouch_since_sba: false,
                    growth: Stats::default(),
                    gained_keywords: Keywords::NONE,
                    text_changes: Default::default(),
                    counters: InitialCounters::default(),
                    used_abilities: 0,
                    loyalty_usage: LoyaltyUsage::UNUSED,
                    class_level: 1,
                    attached_to: None,
                    attached_to_player: None,
                };
                if id as usize == self.state.objects.len() {
                    self.state.objects.push(object);
                } else {
                    self.state.objects[id as usize] = object;
                }
                let before = self.object_view(id);
                let object = &mut self.state.objects[id as usize];
                object.zone = Zone::Battlefield;
                object.generation = generation
                    .checked_add(1)
                    .capacity("object generation exhausted");
                object.tapped = tapped;
                object.summoning_sick = true;
                if let Some(d) = defenders
                    && self.current_kinds(id) & crate::cards::BATTLE_KIND == 0
                {
                    self.state.attack_declared = true;
                    self.state.attackers.push(Attacker {
                        card: id,
                        defender: Some(d[index]),
                        blocked: false,
                    });
                }
                if token.role().is_some() {
                    let recipient = attachment.or_rollback("Role creation requires an attachment");
                    self.state.objects[id as usize].attached_to = Some(recipient);
                    self.record_role(
                        self.object_ref(id),
                        recipient,
                        timestamp.or_rollback("timestamp"),
                    );
                }
                self.record_nonland_entry(controller, id, self.current_kinds(id));
                self.register_battlefield_sources(id);
                events.push(ZoneChange {
                    was_card: false,
                    was_face_down: false,
                    linked_exile_life: None,
                    replacement_token: None,
                    melded_after: None,
                    merged_after: None,
                    token_created: true,
                    shuffled_in_place: false,
                    revealed_by_move: false,
                    cast_event: None,
                    convokers: None,
                    tribute: None,
                    entry_counter_player: Some(controller),
                    graveyard_observers: None,
                    returned_hand_observers: None,
                    battlefield_departure_observers: None,
                    was_cast: false,
                    cast_with_revealed_or_controlled_subtype: false,
                    cast_origin: None,
                    evoked: false,
                    spectacle: false,
                    surged: false,
                    gift: None,
                    before,
                    after: self.object_ref(id),
                    destination: Zone::Battlefield,
                    moved: true,
                    sacrificed_by: None,
                    offspring_paid: false,
                    kicked: false,
                    kicker_count: 0,
                    bargained: false,
                    x: 0,
                    evidence_collected: false,
                });
                index += 1;
            }
        }
        // Every newcomer exists before any entry event inspects the battlefield.
        self.finish_zone_events(&events, &[]);
        if capture {
            events.iter().map(|e| e.after).collect()
        } else {
            Vec::new()
        }
    }

    pub(super) fn cease_token(&mut self, id: CardId) {
        if self.state.objects[id as usize].zone == Zone::Graveyard {
            self.unregister_graveyard_sources(id);
        }
        self.clear_copy_recipe(self.object_ref(id));
        let object = &mut self.state.objects[id as usize];
        assert!(object.is_token());
        assert!(!matches!(object.zone, Zone::Battlefield | Zone::Outside));
        if object.zone == Zone::Library {
            self.state.players[object.owner.index()]
                .library
                .retain(|&card| card != id);
        }
        self.state.exile_links.retain(|link| {
            link.exiled
                != ObjectRef {
                    card: id,
                    generation: object.generation,
                }
        });
        object.zone = Zone::Outside;
        object.generation = object
            .generation
            .checked_add(1)
            .capacity("object generation exhausted");
        object.tapped = false;
        object.summoning_sick = false;
        object.damage = 0;
        object.damaged_this_turn = false;
        object.damage_dealt_this_turn = DamageDealtThisTurn::None;
        object.targeted_this_turn_by = 0;
        object.exerted_this_turn = false;
        object.incarnation_history = IncarnationHistory::EMPTY;
        object.deathtouch_since_sba = false;
        object.growth = Stats::default();
        object.gained_keywords = Keywords::NONE;
        object.text_changes = Default::default();
        object.counters = InitialCounters::default();
        object.used_abilities = 0;
        object.loyalty_usage = LoyaltyUsage::UNUSED;
        object.class_level = 1;
        object.attached_to = None;
        object.attached_to_player = None;
        // No zone-change event: this game object ceases to exist (CR111.7).
        self.set_counters(id, Counters::default());
        self.state.free_tokens.push(id);
    }
}
