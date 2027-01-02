//! Rare failed proposals caused by another player's mandatory entry choices.
//! The borrowed funding solver never owns this checkpoint or clones a Game.
//! Failed proposals offer selective legal mana-ability reversal (CR733.1),
//! preserving irreversible library actions and the completed events that remain.
use super::*;

enum PaymentCheck {
    Deferred,
    Committed,
    Checked(bool),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CastRollback {
    pub(super) before: State,
    pub(super) player: Player,
    pub(super) spell: CardId,
    foreign_choice: bool,
    bytes: usize,
    pub(super) events: legality_work::Rows<cast_rollback_mana::ManaEvent>,
    pub(super) replay: Option<Box<cast_rollback_mana::ManaReplay>>,
    pub(super) capture: Option<Box<cast_mana_recording::ManaCapture>>,
    pub(super) public_hand_cards: legality_work::Rows<CardId>,
    pub(super) obscured_hand_cards: legality_work::Rows<CardId>,
    pub(super) public_face_down: legality_work::Rows<ObjectRef>,
    pub(super) obscured_face_down: legality_work::Rows<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CastRollback {
    fn new(before: State, player: Player, spell: CardId) -> Self {
        // A wrapper reuses the exact initialized-state accounting without cloning
        // the already owned checkpoint or allocating a second game tree.
        let checkpoint = Game {
            state: before,
            revision: 0,
            settled_handoff: None,
        };
        let bytes =
            checkpoint.state_bytes() + std::mem::size_of::<Self>() - std::mem::size_of::<State>();
        Self {
            before: checkpoint.state,
            player,
            spell,
            foreign_choice: false,
            bytes,
            events: Default::default(),
            replay: None,
            capture: None,
            public_hand_cards: Default::default(),
            obscured_hand_cards: Default::default(),
            public_face_down: Default::default(),
            obscured_face_down: Default::default(),
        }
    }
    pub(super) fn bytes(&self) -> usize {
        self.bytes
            + (self.public_hand_cards.len() + self.obscured_hand_cards.len())
                * std::mem::size_of::<CardId>()
            + (self.public_face_down.len() + self.obscured_face_down.len())
                * std::mem::size_of::<ObjectRef>()
            + self.events.iter().map(|e| e.bytes()).sum::<usize>()
            + self.replay.as_ref().map_or(0, |r| r.bytes())
            + self.capture.as_ref().map_or(0, |r| r.bytes())
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// CR 602.2a and 701.20a reveal the source of a hand activation until that
    /// ability leaves the stack. A copy makes no new reveal, and a card that
    /// leaves and returns to the hand is a different object.
    fn live_hand_activation_source(&self, item: &SpellView) -> Option<ObjectRef> {
        if item.is_copy || !matches!(item.kind, StackKind::ActivatedAbility { .. }) {
            return None;
        }
        let source = item.source?.object;
        let object = self.state.objects.get(source.card as usize)?;
        (object.zone == Zone::Hand && object.generation == source.generation).then_some(source)
    }

    pub(super) fn reveal_hand_activation_source(&mut self, item: &SpellView) {
        if let Some(source) = self.live_hand_activation_source(item) {
            self.remember_public_hand(source);
        }
    }

    // Record public knowledge while the checkpoint incarnation is still in hand.
    pub(super) fn remember_public_hand(&mut self, reference: ObjectRef) {
        if let Some(rollback) = &mut self.state.cast_rollback
            && rollback
                .before
                .objects
                .get(reference.card as usize)
                .is_some_and(|o| o.zone == Zone::Hand && o.generation == reference.generation)
            && !rollback.obscured_hand_cards.contains(&reference.card)
            && !rollback.public_hand_cards.contains(&reference.card)
        {
            rollback.public_hand_cards.push(reference.card);
        }
        if !self.state.known_hand.contains(&reference) {
            self.state.known_hand.push(reference);
        }
    }
    /// Publish a whole reveal in exact order while preserving prior knowledge
    /// and the cast rollback witnesses. Each cohort is indexed once.
    pub(super) fn remember_public_hand_batch(&mut self, references: &[ObjectRef]) {
        match references {
            [] => return,
            [reference] => return self.remember_public_hand(*reference),
            _ => {}
        }
        if let Some(rollback) = &mut self.state.cast_rollback {
            let obscured = linear::IdSet::cards(&rollback.obscured_hand_cards);
            let mut prior = linear::IdSet::cards(&rollback.public_hand_cards);
            for reference in references {
                if rollback
                    .before
                    .objects
                    .get(reference.card as usize)
                    .is_some_and(|o| o.zone == Zone::Hand && o.generation == reference.generation)
                    && !obscured.contains(u128::from(reference.card))
                    && prior.insert(u128::from(reference.card))
                {
                    rollback.public_hand_cards.push(reference.card);
                }
            }
        }
        let mut known = linear::IdSet::objects(&self.state.known_hand);
        self.state.known_hand.extend(
            references
                .iter()
                .copied()
                .filter(|&reference| known.insert(linear::identity(Some(reference)))),
        );
    }

    pub(super) fn remember_revealed_disguise(&mut self, id: CardId) {
        if let Some(rollback) = &mut self.state.cast_rollback
            && rollback
                .before
                .objects
                .get(id as usize)
                .is_some_and(|o| matches!(o.zone, Zone::Hand | Zone::Library))
            && !rollback.obscured_hand_cards.contains(&id)
            && !rollback.public_hand_cards.contains(&id)
        {
            rollback.public_hand_cards.push(id);
        }
    }
    pub(super) fn restore_public_hand_knowledge(
        &mut self,
        current: &State,
        cards: &[CardId],
        obscured: &[CardId],
    ) {
        // A card publicly revealed during payment keeps its physical ID. Knowledge of
        // the object still requires the exact incarnation in that hand.
        let hidden = linear::IdSet::cards(obscured);
        self.state
            .known_hand
            .retain(|reference| !hidden.contains(reference.card));
        let mut known = linear::IdSet::objects(&self.state.known_hand);
        let mut included = linear::IdSet::cards(cards);
        let mut additions = Vec::new();
        let mut public = cards.to_vec();
        for reference in &current.known_hand {
            if !hidden.contains(reference.card)
                && self
                    .state
                    .objects
                    .get(reference.card as usize)
                    .is_some_and(|o| o.zone == Zone::Hand && o.generation == reference.generation)
                && included.insert(reference.card)
            {
                public.push(reference.card);
            }
        }
        for id in public {
            if hidden.contains(id) {
                continue;
            }
            let Some(object) = self.state.objects.get(id as usize) else {
                continue;
            };
            let owner = object.owner;
            if object.zone == Zone::Hand {
                let reference = self.object_ref(id);
                if known.insert(linear::identity(Some(reference))) {
                    additions.push(reference);
                }
            } else if object.zone == Zone::Library
                && self.state.players[owner.index()].library.last() == Some(&id)
                // A hidden library movement could have obscured the exact card.
                && current.objects.get(id as usize).is_some_and(|object| object.zone != Zone::Library)
            {
                self.remember_library_top(owner, self.object_ref(id));
            }
        }
        if !additions.is_empty() {
            self.state.known_hand.extend(additions);
        }
    }
    // Face-down exile is marked after the zone move, so sample completed
    // actions rather than assuming an exile destination is public at commit.
    pub(super) fn capture_public_hand_exiles(&mut self) {
        let Some(rollback) = self.state.cast_rollback.as_ref() else {
            return;
        };
        let hidden = linear::IdSet::cards(&rollback.obscured_hand_cards);
        let mut known = linear::IdSet::cards(&rollback.public_hand_cards);
        let public = ability_evaluation::during_visit(self, || {
            self.state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(id, object)| {
                    let original = rollback.before.objects.get(id)?;
                    let id = id as CardId;
                    (original.zone == Zone::Hand
                        && object.zone == Zone::Exile
                        && !hidden.contains(id)
                        && self.can_view_hideaway(original.owner.other(), self.object_ref(id))
                        && known.insert(id))
                    .then_some(id)
                })
                .collect::<Vec<_>>()
        });
        if !public.is_empty() {
            self.state
                .cast_rollback
                .as_mut()
                .or_rollback("cast rollback")
                .public_hand_cards
                .extend(public);
        }
    }
    // A private choice may move any of the choosing player's hand cards.
    // Keeping a public reference for an unchosen card would disclose that choice.
    pub(super) fn obscure_private_hand_selection(&mut self, player: Player) {
        self.obscure_private_hand_selection_matching(player, |_| true);
    }

    pub(super) fn obscure_private_hand_selection_matching(
        &mut self,
        player: Player,
        matches: impl Fn(Card) -> bool,
    ) {
        // Private choices can conceal previously seen cards, except for the
        // exact objects still revealed by active hand abilities.
        let revealed: Vec<_> = self
            .stack_items_for_targets()
            .chain(
                self.state
                    .announcing
                    .iter()
                    .map(|announcement| &announcement.item),
            )
            .chain(
                self.state
                    .mana_announcement_stack
                    .iter()
                    .flat_map(|frames| frames.iter().map(|frame| &frame.announcement.item)),
            )
            .filter_map(|item| self.live_hand_activation_source(item))
            .collect();
        let revealed = linear::IdSet::objects(&revealed);
        if self.state.cast_rollback.is_some() {
            let candidates: Vec<_> = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(id, object)| {
                    (object.zone == Zone::Hand
                        && object.owner == player
                        && object.is_card()
                        && matches(object.card)
                        && !revealed
                            .contains(linear::identity(Some(self.object_ref(id as CardId)))))
                    .then_some(id as CardId)
                })
                .collect();
            self.obscure_rollback_hand_cards(&candidates);
        }
        let objects = &self.state.objects;
        self.state.known_hand.retain(|reference| {
            objects.get(reference.card as usize).is_some_and(|object| {
                object.generation == reference.generation
                    && (object.owner != player
                        || !matches(object.card)
                        || revealed.contains(linear::identity(Some(*reference))))
            })
        });
    }

    // Once an original hand card enters a hidden library, its physical ID is
    // no longer public evidence that later objects are the same card.
    pub(super) fn obscure_rollback_hand_card(&mut self, id: CardId) {
        self.obscure_rollback_hand_cards(&[id]);
    }
    fn obscure_rollback_hand_cards(&mut self, ids: &[CardId]) {
        if ids.is_empty() {
            return;
        }
        let Some(rollback) = self.state.cast_rollback.as_mut() else {
            return;
        };
        let mut hidden = linear::IdSet::cards(&rollback.obscured_hand_cards);
        for &id in ids {
            if rollback
                .before
                .objects
                .get(id as usize)
                .is_some_and(|o| matches!(o.zone, Zone::Hand | Zone::Library))
                && hidden.insert(id)
            {
                rollback.obscured_hand_cards.push(id);
            }
        }
        rollback
            .public_hand_cards
            .retain(|&known| !hidden.contains(known));
    }
    pub(super) fn begin_combat_rollback(&mut self, actor: Player) {
        assert!(self.state.cast_rollback.is_none());
        self.state.cast_rollback = Some(Box::new(CastRollback::new(
            self.state.clone(),
            actor,
            CardId::MAX,
        )));
    }
    pub(super) fn prepare_cast_rollback(&mut self, actor: Player, action: &Action) {
        self.capture_public_hand_exiles();
        let private_draw_pick =
            self.draw_look_pending() && matches!(action, Action::SelectLibrary { .. });
        if let Some(rollback) = &mut self.state.cast_rollback {
            if actor != rollback.player
                && (private_draw_pick
                    || matches!(
                        action,
                        Action::ChooseEntryCopy { .. }
                            | Action::ChooseNextEntryCopy { .. }
                            | Action::ChooseEntryExile { .. }
                            | Action::FinishEntryExile
                            | Action::ChooseEntryDevour { .. }
                            | Action::FinishEntryDevour
                            | Action::ProcessExiledCard { .. }
                            | Action::ProcessExiledPile { .. }
                            | Action::DeclineProcessing
                            | Action::ChooseEntryRiot { .. }
                            | Action::ChooseEntryUnleash { .. }
                            | Action::ChooseEntryTributeOrder { .. }
                            | Action::ChooseEntryTribute { .. }
                            | Action::ChooseEntryBehold { .. }
                            | Action::ChooseEntryValue { .. }
                            | Action::ChooseEntryLife { .. }
                            | Action::ChooseAuraAttachment { .. }
                            | Action::ChooseAuraPlayerAttachment { .. }
                            | Action::ChooseEntryReplacement { .. }
                            | Action::ChooseEntryReplacementEntrant { .. }
                            | Action::ChooseEntryTimestamp { .. }
                            | Action::ChooseReplacement { .. }
                            | Action::ChooseResolvedDamageReplacement { .. }
                            | Action::ChooseResolvedCounterReplacement { .. }
                            | Action::ChooseResolvedTokenReplacement { .. }
                            | Action::ChooseSpellCopyOrder { .. }
                            | Action::ChooseDrawReplacement { .. }
                            | Action::ChooseEmptyHandDrawReplacement { .. }
                            | Action::ChooseDrawRedirect { .. }
                            | Action::ChooseDrawExileReplacement { .. }
                            | Action::ChoosePersistentDrawExile { .. }
                            | Action::ChooseFaceDownDrawExile { .. }
                            | Action::ChooseDrawLookReplacement { .. }
                            | Action::ChooseCyclingDrawExile { .. }
                            | Action::ChooseSkipEmptyDrawReplacement { .. }
                            | Action::ChooseWinEmptyDrawReplacement { .. }
                            | Action::RevealDrawnCard
                            | Action::DeclineDrawnCardReveal
                            | Action::ChooseSelfCounterReplacement { .. }
                            | Action::ChooseZoneReplacement { .. }
                            | Action::OrderDiscardedLibraryTop { .. }
                            | Action::ChooseGameLossReplacement { .. }
                            | Action::ChooseGameLossDestination { .. }
                            | Action::ChooseMeldOrder { .. }
                            | Action::ChooseMergeOrder { .. }
                    ))
            {
                rollback.foreign_choice = true;
            }
            return;
        }
        if let Action::BeginFaceUp { object, .. }
        | Action::BeginFaceUpX { object, .. }
        | Action::BeginMorphFaceUp { object, .. } = *action
        {
            let mut rollback = CastRollback::new(self.state.clone(), actor, CardId::MAX);
            rollback.public_face_down.push(object);
            self.state.cast_rollback = Some(Box::new(rollback));
            return;
        }
        if matches!(
            action,
            Action::BeginRoomUnlock { .. }
                | Action::AnnounceForetell { .. }
                | Action::AnnounceSuspend { .. }
                | Action::BeginCompanion
        ) {
            let rollback = CastRollback::new(self.state.clone(), actor, CardId::MAX);
            self.state.cast_rollback = Some(Box::new(rollback));
            return;
        }
        let card = match *action {
            Action::AttemptHiddenLinkedPlay { source, marker }
            | Action::AttemptHiddenLinkedDisguise { source, marker }
            | Action::AttemptHiddenLinkedMorph { source, marker } => {
                self.hidden_linked_object(source, marker)
                    .or_rollback("approved blind proposal")
                    .card
            }
            Action::AnnounceCast { card }
            | Action::AnnounceExile { card }
            | Action::AnnounceAirbend { card, .. }
            | Action::AnnounceExileLife { card, .. }
            | Action::AnnounceLibraryLife { card, .. }
            | Action::AnnounceExileFree { card, .. }
            | Action::AnnounceExileFreeWithBottomReplacement { card, .. }
            | Action::AnnounceLinkedFree { card, .. }
            | Action::AnnounceLinkedExileCounterCost { card, .. }
            | Action::AnnounceFlashSurcharge { card }
            | Action::AnnounceGraveyardFlashSurcharge { card }
            | Action::AnnounceWarp { card }
            | Action::AnnounceGrantedWarp { card, .. }
            | Action::AnnounceDisguise { card }
            | Action::AnnounceMorph { card }
            | Action::AnnounceDisguiseGraveyard { card, .. }
            | Action::AnnounceMorphGraveyard { card, .. }
            | Action::AnnounceSourceGraveyardDisguise { card, .. }
            | Action::AnnounceSourceGraveyardMorph { card, .. }
            | Action::AnnounceSneak { card, .. }
            | Action::AnnounceCleave { card, .. }
            | Action::AnnounceOverload { card, .. }
            | Action::AnnounceMutate { card, .. }
            | Action::AnnounceWebSlinging { card, .. }
            | Action::AnnounceBeamMeUp { card, .. }
            | Action::AnnounceAdventure { card }
            | Action::AnnounceOmen { card }
            | Action::AnnounceRoom { card, .. }
            | Action::AnnouncePrototype { card, .. }
            | Action::AnnounceSplit { card, .. }
            | Action::AnnounceGraveyardRoom { card, .. }
            | Action::AnnounceBack { card }
            | Action::AnnounceGraveyardBack { card, .. }
            | Action::AnnouncePlotted { card }
            | Action::AnnouncePlottedFace { card, .. }
            | Action::AnnounceHarmonize { card }
            | Action::AnnounceGrantedHarmonize { card, .. }
            | Action::AnnounceMayhem { card }
            | Action::AnnounceGrantedMayhem { card, .. }
            | Action::AnnounceFlashback { card }
            | Action::AnnounceGrantedFlashback { card, .. }
            | Action::AnnounceGrantedZeroFlashback { card, .. }
            | Action::AnnounceFaceFlashback { card, .. }
            | Action::AnnounceGrantedFixedFlashback { card, .. }
            | Action::AnnounceFree { card, .. }
            | Action::AnnounceFreeCounterGraveyard { card, .. }
            | Action::AnnounceFreeGraveyardPermanent { card, .. }
            | Action::AnnounceFreeGraveyardAdditionalCosts { card, .. }
            | Action::AnnounceFreeFromPermission { card, .. }
            | Action::AnnounceCounterGraveyard { card }
            | Action::AnnounceGraveyardAdditionalCosts { card }
            | Action::AnnounceGraveyardFinality { card, .. }
            | Action::AnnounceSourceGraveyard { card, .. }
            | Action::Cast { card, .. }
            | Action::BeginCast { card, .. } => card,
            Action::AnnounceDisturb { object, .. }
            | Action::AnnounceForetold { object, .. }
            | Action::AnnounceLinkedAlternative { object, .. }
            | Action::CastExiledDuringResolution { object, .. }
            | Action::CastRevealedDuringResolution { object, .. }
            | Action::CastFreeDuringResolution { object, .. }
            | Action::AnnounceBlitz { object }
            | Action::AnnounceBlitzWithOrigin { object, .. }
            | Action::AnnounceDash { object, .. }
            | Action::AnnounceTaxedExile { object, .. }
            | Action::AnnounceExileForZero { object, .. }
            | Action::AnnounceGraveyardFace { object, .. }
            | Action::AnnounceFreeWithOrigin { object, .. }
            | Action::AnnounceCounterLimitedZeroCast { object, .. }
            | Action::AnnounceCastWithManaAlternative { object, .. }
            | Action::AnnouncePrintedManaAndGraveyardExile { object, .. }
            | Action::AnnounceEmerge { object, .. }
            | Action::AnnouncePrintedManaAlternative { object, .. }
            | Action::AnnounceCastWithTreasureAlternative { object, .. }
            | Action::AnnounceCastWithEvidenceAlternative { object, .. }
            | Action::AnnounceLinkedPaid { object, .. }
            | Action::AnnounceExileAllowance { object, .. }
            | Action::AnnounceExileAllowanceBlitz { object, .. }
            | Action::AnnounceExileAllowanceAlternative { object, .. }
            | Action::AnnounceLinkedWaterbend { object, .. }
            | Action::AnnounceGraveyardPaid { object, .. }
            | Action::AnnounceJumpStart { object, .. }
            | Action::AnnounceEscape { object, .. }
            | Action::AnnounceLibraryTop { object, .. }
            | Action::AnnounceSelfGraveyardWithCounter { object, .. }
            | Action::AnnounceGraveyardWithLife { object, .. } => object.card,
            Action::AnnounceSelectedOutsidePermanent { .. }
            | Action::AnnounceSelectedOutsideSpell { .. } => {
                self.state
                    .outside_play
                    .as_ref()
                    .or_rollback("outside play")
                    .object
                    .card
            }
            Action::PlayGraveyardPermanent { card, .. }
            | Action::PlaySourceGraveyardLand { card, .. }
                if !self.state.objects[card as usize].card.is_land() =>
            {
                card
            }
            _ => return,
        };
        // Foreign entry choices currently arise from immediate linked returns.
        // Allocate no checkpoint when no opponent-owned return is possible.
        if !self.state.exile_links.iter().any(|link| {
            link.return_zone == Zone::Battlefield
                && self.object_ref(link.exiled.card) == link.exiled
                && self.state.objects[link.exiled.card as usize].zone == Zone::Exile
                && self.state.objects[link.exiled.card as usize].owner != actor
        }) {
            return;
        }
        let mut before = self.clone();
        if matches!(action, Action::AttemptHiddenLinkedPlay { .. }) {
            // The face-up proposal reveals this pile even if payment later fails.
            // Restore its original marker and link with the knowledge both gained.
            before.remember_face_down_exile(before.object_ref(card), 0b11, None);
        }
        self.state.cast_rollback = Some(Box::new(CastRollback::new(before.state, actor, card)));
    }
    pub(super) fn mark_foreign_cast_choice(&mut self) {
        if let Some(r) = &mut self.state.cast_rollback {
            r.foreign_choice = true;
        }
    }
    pub(super) fn foreign_cast_choice_pending(&self) -> bool {
        self.state
            .cast_rollback
            .as_ref()
            .is_some_and(|r| r.foreign_choice)
    }
    pub(super) fn finish_cast_rollback(&mut self, fundable: bool) {
        self.capture_public_hand_exiles();
        if !fundable {
            // An unsuccessful private preview is discarded in full.
            // Only a real player choice can require a rollback replay.
            auto_tap::limits::manual_only();
            let Some(rollback) = self.state.cast_rollback.take() else {
                return;
            };
            if !rollback.events.is_empty() {
                let current = self.state.clone();
                assert!(self.start_mana_rollback(rollback, current));
                return;
            }
            let current = std::mem::replace(&mut self.state, rollback.before);
            self.complete_cast_rollback_restore(
                &current,
                rollback.spell,
                &rollback.public_hand_cards,
                &rollback.obscured_hand_cards,
                &rollback.public_face_down,
                &rollback.obscured_face_down,
            );
            return;
        }
        if let Some(r) = &mut self.state.cast_rollback {
            r.foreign_choice = false;
        }
    }
    pub(super) fn complete_cast_rollback_restore(
        &mut self,
        current: &State,
        spell: CardId,
        public_hand_cards: &[CardId],
        obscured_hand_cards: &[CardId],
        public_face_down: &[ObjectRef],
        obscured_face_down: &[ObjectRef],
    ) {
        self.preserve_irreversible_cast_library_changes(current, spell);
        self.restore_public_hand_knowledge(current, public_hand_cards, obscured_hand_cards);
        self.restore_public_face_down(current, public_face_down, obscured_face_down);
        // A refusal to pay for another player's declaration requires a fresh
        // proposal. Otherwise keep only a still-legal prepayment declaration.
        if self.state.pending == Pending::Blockers
            && (self.block_declaration_chooser() != self.state.active.other()
                || !self
                    .state
                    .selected_blocks
                    .iter()
                    .all(|&(blocker, attacker)| {
                        self.state.attackers.iter().any(|a| a.card == attacker)
                            && self.can_block_pair(blocker, attacker)
                    }))
        {
            self.clear_block_declaration();
        }
        // Undone proposal triggers disappear; retain the original priority holder.
        if self.state.resolving.is_none() && self.state.pending == Pending::Priority {
            self.state_based_actions();
            self.prepare_triggers();
        }
    }

    // Called after entry, replacement and tap-bonus choices have settled.
    // A suspended payment still owns its checkpoint. A successful check only
    // consumes the foreign choice, since another cost may cause another return.
    // Return true when reversal has taken over the priority/trigger handoff.
    pub(super) fn settle_cast_rollback(&mut self) -> bool {
        let Some(rollback) = self.state.cast_rollback.as_ref() else {
            return false;
        };
        match self.rollback_payment_check(rollback) {
            PaymentCheck::Deferred => (),
            PaymentCheck::Committed => self.state.cast_rollback = None,
            PaymentCheck::Checked(fundable) => {
                if !fundable || rollback.foreign_choice {
                    self.finish_cast_rollback(fundable);
                }
                return !fundable;
            }
        }
        false
    }

    fn rollback_payment_check(&self, rollback: &CastRollback) -> PaymentCheck {
        use PaymentCheck::*;
        // A zone replay reinstates the foreign decision after consuming its
        // saved picks. Never restore a checkpoint out from under the replay.
        if rollback.replay.is_some()
            || self
                .state
                .zone_rules
                .as_ref()
                .is_some_and(|z| z.has_checkpoint())
            || self.state.entry_batch.is_some()
            || self.state.replacements.is_some()
            || self.state.transform_choices.is_some()
            || matches!(self.state.pending, Pending::EffectMana { .. })
                && rollback.capture.is_some()
        {
            return Deferred;
        }
        let foreign = rollback.foreign_choice;
        // The root owns the checkpoint, but a mana child can still be paying
        // or producing mana for it. Check that continuation in its live world.
        if foreign && let Some(fundable) = self.current_cast_costs_fundable() {
            return Checked(fundable);
        }
        if self
            .state
            .root_announcement()
            .is_some_and(|a| a.item.kind == StackKind::Spell)
            || matches!(self.state.pending, Pending::RevealedLinkedPlay { .. })
        {
            return Deferred;
        }
        // These payments also require an unconditional check whenever their
        // own prompt resumes, even without another player's intervention.
        let pending = &self.state.pending;
        let fundable = if let Some(payment) = &self.state.combat_payment {
            (foreign || *pending == payment.pending())
                .then(|| self.combat_tax_fundable(payment.player, payment.generic))
        } else if self.state.attack_enlist.is_some() || self.state.attack_exert.is_some() {
            // Optional attack choices share the original combat payment checkpoint.
            return Deferred;
        } else if self.face_up_payment().is_some() {
            (foreign || matches!(pending, Pending::FaceUpPayment { .. }))
                .then(|| self.face_up_payment_fundable())
        } else if let Some(request) = self
            .plot_payment()
            .filter(|r| r.foretell || r.suspend_time.is_some())
        {
            (foreign || matches!(pending, Pending::PlotPayment { .. }))
                .then(|| self.plot_payment_fundable(*request))
        } else if let Some(request) = self.state.room_unlock_payment() {
            (foreign || matches!(pending, Pending::RoomUnlockPayment { .. }))
                .then(|| self.can_fund_room_unlock(request))
        } else if self.companion_payment_pending() {
            (foreign || matches!(pending, Pending::CompanionPayment { .. }))
                .then(|| self.can_take_companion(rollback.player))
        } else {
            return Committed;
        };
        fundable.map_or(Deferred, Checked)
    }

    fn preserve_irreversible_cast_library_changes(&mut self, current: &State, spell: CardId) {
        let changed = current
            .players
            .iter()
            .zip(&self.state.players)
            .any(|(a, b)| {
                a.library
                    .iter()
                    .filter(|&&id| id != spell)
                    .ne(b.library.iter().filter(|&&id| id != spell))
            })
            || current.objects.iter().enumerate().any(|(id, o)| {
                o.zone == Zone::Library
                    && self
                        .state
                        .objects
                        .get(id)
                        .is_none_or(|old| old.zone != o.zone || old.generation != o.generation)
            });
        if !changed {
            return;
        }
        // Supported irreversible cost movements are self-shuffles from hand or
        // battlefield. Replay only their silent zone commits, using the normal
        // exact-reference cleanup; never dispatch the undone cast's observers.
        let retained =
            current
                .objects
                .iter()
                .enumerate()
                .filter_map(|(id, o)| {
                    (o.zone == Zone::Library
                        && self.state.objects.get(id).is_some_and(|old| {
                            old.zone != o.zone || old.generation != o.generation
                        }))
                    .then_some((id as CardId, *o))
                })
                .collect::<Vec<_>>();
        let restored_spell = self
            .state
            .players
            .iter()
            .enumerate()
            .find_map(|(p, player)| {
                player
                    .library
                    .iter()
                    .position(|&id| id == spell)
                    .map(|at| (p, player.library.len() - 1 - at))
            });
        let before: Vec<_> = retained
            .iter()
            .map(|(id, _)| self.object_view(*id))
            .collect();
        self.capture_event_object_facts(before.iter());
        self.capture_source_quantities(before.iter());
        for (id, object) in retained {
            let before = self.object_view(id);
            if before.zone != Zone::Library {
                self.commit_planned_zone_move(
                    before,
                    zone_replacements::Plan::unreplaced(Zone::Library),
                    false,
                    Counters::default(),
                    EntryIdentity::default(),
                    ZoneObservers::default(),
                );
            }
            let temporary = self.object_ref(id);
            self.clear_copy_recipe(temporary);
            self.state.objects[id as usize] = object;
            let reference = self.object_ref(id);
            let counters = live_counters::amounts(
                &current.named_counters,
                reference,
                current.objects[id as usize].counters,
            )
            .to_owned();
            self.set_counters(id, counters);
            if let Some(recipe) = current.copy_recipes.as_ref().and_then(|rows| {
                rows.iter()
                    .find(|r| r.object == reference)
                    .map(|r| r.recipe)
            }) {
                self.set_copy_recipe(reference, recipe);
            }
        }
        for (player, now) in self.state.players.iter_mut().zip(&current.players) {
            player.library = now.library.clone();
        }
        // Library-to-stack casting can reverse even when a later shuffle cannot.
        // Preserve the restored spell's original library position (currently top).
        if let Some((p, distance_from_top)) = restored_spell {
            let library = &mut self.state.players[p].library;
            if !library.contains(&spell) {
                let at = library.len().saturating_sub(distance_from_top);
                library.insert(at, spell);
            }
        }
        self.state.rng = current.rng;
        self.state.search_chance.clone_from(&current.search_chance);
        // Restoring the proposal cannot conceal an irreversible reveal.
        self.state.zone_reveals = current.zone_reveals.clone();
        self.refresh_controllers();
        self.prune_linked_exiles();
    }
}
