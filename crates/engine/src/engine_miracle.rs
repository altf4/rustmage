//! First-draw revelation and deferred draws are private, owned transactions.
use super::*;
use crate::cards::StaticAbilityFragment;
use ability_world::CharacteristicWorld;
use std::collections::VecDeque;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct MiracleChoiceView {
    pub object: ObjectRef,
    pub card: Card,
    pub can_reveal: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct FirstDrawRevealView {
    pub object: ObjectRef,
    pub card: Card,
    pub source: ObjectRef,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum RevealKind {
    Miracle(Option<(AttachmentTriggerView, u16)>),
    FirstDraw { source: ObjectRef, trigger: u16 },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct RevealChoice {
    player: Player,
    object: ObjectRef,
    kind: RevealKind,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct DrawReplacementView {
    pub player: Player,
    pub additional_sources: Vec<ObjectRef>,
    pub doubling_sources: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub empty_hand_sources: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub redirect_sources: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exile_sources: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub persistent_exile_sources: Vec<(ObjectRef, u16)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub face_down_exile_sources: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cycling_exile_sources: Vec<(ObjectRef, u16)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub look_sources: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub skip_empty_sources: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub win_empty_sources: Vec<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct DrawOrder {
    request: DrawRequest,
    additional: legality_work::Rows<ObjectRef>,
    doublers: legality_work::Rows<ObjectRef>,
    empty_hand: legality_work::Rows<ObjectRef>,
    redirects: legality_work::Rows<ObjectRef>,
    substitutions: legality_work::Rows<DrawSubstitution>,
    skip_empty: legality_work::Rows<ObjectRef>,
    win_empty: legality_work::Rows<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct DrawRequest {
    player: Player,
    original_player: Player,
    amount: u128,
    batch_checked: bool,
    /// CR 614.5. Every child inherits its ancestors' applied effects but
    /// never those chosen on a sibling. Include exact object generations.
    applied: legality_work::Rows<DrawChange>,
    /// The activating hand object and its pre-discard types. This survives
    /// copied abilities, draw splitting and an intervening card movement.
    cycled: Option<(ObjectRef, u16)>,
    /// The owning resolution and what an actual draw contributes to it.
    followup: Option<(u64, DrawFollowup)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DrawFollowup {
    Remember,
    RememberObject,
    Discard(u16),
    RevealAndRemoveSourceLoyalty,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DrawCompletion {
    player: Player,
    object: ObjectRef,
    resolution: u64,
    followup: DrawFollowup,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DrawChange {
    Additional(ObjectRef),
    Double(ObjectRef),
    EmptyHand(ObjectRef),
    Redirect(ObjectRef),
}

impl DrawChange {
    fn key(self) -> u128 {
        let (source, tag) = match self {
            Self::Additional(source) => (source, 0u128),
            Self::Double(source) => (source, 1),
            Self::EmptyHand(source) => (source, 2),
            Self::Redirect(source) => (source, 3),
        };
        (linear::identity(Some(source)) << 2) | tag
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum DrawTask {
    Draw(DrawRequest),
    LoseLife(Player, i128),
}

impl DrawRequest {
    fn replace_exact_draw(&mut self) {
        if self
            .followup
            .is_some_and(|(_, followup)| followup == DrawFollowup::RevealAndRemoveSourceLoyalty)
        {
            self.followup = None;
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct Protection {
    objects: legality_work::Rows<CardId>,
    source: ObjectRef,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DrawSubstitution {
    Next(ObjectRef),
    Each { source: ObjectRef, amount: u16 },
    LinkedFaceDown(ObjectRef),
    Look(ObjectRef),
    Cycling { source: ObjectRef, kinds: u16 },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DrawExileReplacement {
    player: Player,
    source: ObjectRef,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct DrawLook {
    player: Player,
    cards: legality_work::Rows<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct MiracleState {
    look: Option<DrawLook>,
    choice: Option<RevealChoice>,
    draw_order: Option<DrawOrder>,
    remaining_choices: VecDeque<RevealChoice>,
    after_reveal: Option<DrawCompletion>,
    draws: VecDeque<DrawTask>,
    cycling_cast: bool,
    protection: legality_work::Rows<Protection>,
    exile_replacements: legality_work::Rows<DrawExileReplacement>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(data: &Option<Box<MiracleState>>) -> usize {
    data.as_ref().map_or(0, |s| {
        std::mem::size_of::<MiracleState>()
            + s.look
                .as_ref()
                .map_or(0, |look| std::mem::size_of_val(look.cards.as_slice()))
            + s.remaining_choices.len() * std::mem::size_of::<RevealChoice>()
            + s.draws
                .iter()
                .map(|task| {
                    std::mem::size_of::<DrawTask>()
                        + match task {
                            DrawTask::Draw(r) => std::mem::size_of_val(r.applied.as_slice()),
                            DrawTask::LoseLife(..) => 0,
                        }
                })
                .sum::<usize>()
            + s.draw_order.as_ref().map_or(0, |r| {
                (r.additional.len()
                    + r.doublers.len()
                    + r.skip_empty.len()
                    + r.win_empty.len()
                    + r.empty_hand.len()
                    + r.redirects.len())
                    * std::mem::size_of::<ObjectRef>()
                    + std::mem::size_of_val(r.request.applied.as_slice())
                    + std::mem::size_of_val(r.substitutions.as_slice())
            })
            + s.exile_replacements.len() * std::mem::size_of::<DrawExileReplacement>()
            + s.protection
                .iter()
                .map(|r| {
                    std::mem::size_of::<Protection>()
                        + r.objects.len() * std::mem::size_of::<CardId>()
                })
                .sum::<usize>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn replace_next_draw_with_top_exile_play(
        &mut self,
        player: Player,
        source: ObjectRef,
    ) {
        self.state
            .miracle
            .get_or_insert_default()
            .exile_replacements
            .push(DrawExileReplacement { player, source });
    }
    pub(super) fn expire_draw_exile_replacements(&mut self) {
        if let Some(state) = &mut self.state.miracle {
            state.exile_replacements = Default::default();
            if **state == MiracleState::default() {
                self.state.miracle = None;
            }
        }
    }
    fn draw_exile_replacements(&self, player: Player) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .miracle
            .iter()
            .flat_map(|state| &state.exile_replacements)
            .filter(move |effect| effect.player == player)
            .map(|effect| effect.source)
    }
    fn draw_substitution_sources(
        &self,
        player: Player,
        cycled: Option<(ObjectRef, u16)>,
    ) -> Vec<DrawSubstitution> {
        use ability_world::CharacteristicWorld;
        let mut sources = Vec::new();
        let mut seen = linear::IdSet::default();
        let mut fresh = |offer: DrawSubstitution| {
            let (source, kind, value) = match offer {
                DrawSubstitution::Next(r) => (r, 0u128, 0),
                DrawSubstitution::Each { source, amount } => (source, 1, amount),
                DrawSubstitution::LinkedFaceDown(r) => (r, 2, 0),
                DrawSubstitution::Cycling { source, kinds } => (source, 3, kinds),
                DrawSubstitution::Look(source) => (source, 4, 0),
            };
            seen.insert((linear::identity(Some(source)) << 19) | (kind << 16) | u128::from(value))
        };
        for source in self.draw_exile_replacements(player) {
            let offer = DrawSubstitution::Next(source);
            if fresh(offer) {
                sources.push(offer);
            }
        }
        for id in self.static_source_candidates() {
            let object = &self.state.objects[id as usize];
            if object.controller != player || !self.on_battlefield(id) {
                continue;
            }
            let definition = self
                .copy_recipe(self.object_ref(id))
                .map_or(object.card, |recipe| recipe.definition);
            for fragment in definition.static_fragments() {
                let source = self.object_ref(id);
                let offer = match *fragment {
                    StaticAbilityFragment::ReplaceDrawWithTopExilePlay(amount) => {
                        DrawSubstitution::Each { source, amount }
                    }
                    StaticAbilityFragment::ReplaceCyclingDrawWithSharedTypeCast => {
                        let Some((object, kinds)) = cycled else {
                            continue;
                        };
                        if source == object || kinds & 2 != 0 {
                            continue;
                        }
                        DrawSubstitution::Cycling { source, kinds }
                    }
                    StaticAbilityFragment::ReplaceDrawWithTopThreeChooseHandRestGraveyard => {
                        DrawSubstitution::Look(source)
                    }
                    StaticAbilityFragment::ReplaceDrawWithLinkedFaceDownExile => {
                        DrawSubstitution::LinkedFaceDown(source)
                    }
                    _ => continue,
                };
                let active = if definition == object.card {
                    self.continuous_fragment_available(id, |candidate| {
                        std::ptr::eq(candidate, fragment)
                    })
                } else {
                    self.characteristic_query().printed_abilities_available(id)
                };
                if active && fresh(offer) {
                    sources.push(offer);
                }
            }
        }
        sources
    }
    fn replace_draw(&mut self, player: Player, effect: DrawSubstitution) {
        let amount = match effect {
            DrawSubstitution::Each { amount, .. } => amount,
            DrawSubstitution::Look(_) => {
                self.start_draw_look(player);
                return;
            }
            DrawSubstitution::Cycling { kinds, .. } => {
                if self.exile_until_shared_type_cast(player, kinds) {
                    self.state.miracle.get_or_insert_default().cycling_cast = true;
                }
                return;
            }
            DrawSubstitution::LinkedFaceDown(source) => {
                if let Some(card) = self.top_library_card(player) {
                    let origin = self.copy_ability_origin(source);
                    let events = self.move_objects_raw(&[card], Zone::Exile);
                    for event in &events {
                        if event.moved && event.destination == Zone::Exile {
                            self.remember_linked_face_down_exile(source, origin, event.after);
                        }
                    }
                    self.finish_zone_events(&events, &[]);
                }
                return;
            }
            DrawSubstitution::Next(source) => {
                let effects = &mut self
                    .state
                    .miracle
                    .as_mut()
                    .or_rollback("miracle choice")
                    .exile_replacements;
                let index = effects
                    .iter()
                    .position(|effect| effect.player == player && effect.source == source)
                    .or_rollback("offered draw replacement");
                effects.remove(index);
                1
            }
        };
        self.exile_for_draw(player, u128::from(amount));
    }
    fn start_draw_look(&mut self, player: Player) {
        let cards = exile::top_library_cards(self, player, 3);
        match cards.as_slice() {
            [] => {}
            &[only] => {
                let events = self.move_objects_raw(&[only], Zone::Hand);
                self.finish_zone_events(&events, &[]);
            }
            _ => {
                let cards: Vec<_> = cards
                    .into_iter()
                    .map(|card| self.object_ref(card))
                    .collect();
                self.state.miracle.get_or_insert_default().look = Some(DrawLook {
                    player,
                    cards: cards.into(),
                });
                self.state.pending = Pending::MiracleReveal { player };
            }
        }
    }

    pub(super) fn draw_look_pending(&self) -> bool {
        self.state
            .miracle
            .as_ref()
            .is_some_and(|state| state.look.is_some())
    }

    pub(super) fn visit_draw_look_actions(&self, emit: &mut dyn FnMut(Action) -> bool) -> bool {
        self.state
            .miracle
            .as_ref()
            .and_then(|state| state.look.as_ref())
            .is_some_and(|look| {
                look.cards
                    .iter()
                    .any(|object| emit(Action::SelectLibrary { card: object.card }))
            })
    }

    pub(super) fn draw_look_view(&self, viewer: Player) -> Option<LibrarySelectionView> {
        let look = self.state.miracle.as_ref()?.look.as_ref()?;
        if !self.shares_information(viewer, look.player)
            || !matches!(self.state.pending, Pending::MiracleReveal { .. })
        {
            return None;
        }
        Some(LibrarySelectionView {
            remaining: look
                .cards
                .iter()
                .map(|object| self.object_view(object.card))
                .collect(),
            candidates: look.cards.to_vec(),
            selected: Vec::new(),
            bottom: Vec::new(),
            minimum: 1,
            maximum: 1,
            ordering: false,
            random: false,
            available_colors: None,
            reveal: false,
            public: false,
            simultaneous_look: false,
            other_private_look: Vec::new(),
            destination: "hand",
            remainder: "graveyard",
        })
    }

    pub(super) fn choose_draw_look_card(&mut self, card: CardId) {
        let look = self
            .state
            .miracle
            .as_mut()
            .or_rollback("draw look")
            .look
            .take()
            .or_rollback("draw look choice");
        let remainder: Vec<_> = look
            .cards
            .iter()
            .filter_map(|object| (object.card != card).then_some(object.card))
            .collect();
        let picked = self.move_private_library_picks_to_hand(&[card]);
        let rest = self.move_objects_raw(&remainder, Zone::Graveyard);
        self.finish_zone_events(&picked, &[]);
        self.finish_zone_events(&rest, &[]);
        self.finish_pending_draws();
    }

    fn offer_draw_order(&mut self, order: DrawOrder) {
        self.state.pending = Pending::MiracleReveal {
            player: order.request.player,
        };
        self.state.miracle.get_or_insert_default().draw_order = Some(order);
    }
    pub(super) fn miracle_choice_pending(&self) -> bool {
        self.state
            .miracle
            .as_ref()
            .is_some_and(|s| s.choice.is_some() || s.draw_order.is_some() || s.look.is_some())
    }
    fn private_draw_reveal(&self, viewer: Player) -> Option<&RevealChoice> {
        let choice = self.state.miracle.as_ref()?.choice.as_ref()?;
        (self.shares_information(viewer, choice.player)
            && matches!(self.state.pending, Pending::MiracleReveal { .. }))
        .then_some(choice)
    }

    pub(super) fn miracle_choice_view(&self, viewer: Player) -> Option<MiracleChoiceView> {
        let choice = self.private_draw_reveal(viewer)?;
        let RevealKind::Miracle(grant) = &choice.kind else {
            return None;
        };
        Some(MiracleChoiceView {
            object: choice.object,
            card: self.state.objects[choice.object.card as usize].card,
            can_reveal: grant.is_some(),
        })
    }

    pub(super) fn first_draw_reveal_pending(&self) -> bool {
        self.state
            .miracle
            .as_ref()
            .and_then(|state| state.choice.as_ref())
            .is_some_and(|choice| matches!(choice.kind, RevealKind::FirstDraw { .. }))
    }

    pub(super) fn first_draw_reveal_view(&self, viewer: Player) -> Option<FirstDrawRevealView> {
        let choice = self.private_draw_reveal(viewer)?;
        let RevealKind::FirstDraw { source, .. } = choice.kind else {
            return None;
        };
        Some(FirstDrawRevealView {
            object: choice.object,
            card: self.state.objects[choice.object.card as usize].card,
            source,
        })
    }

    pub(super) fn offer_first_draw_reveal(&mut self, player: Player, card: CardId) {
        if self.state.players[player.index()].cards_drawn_this_turn != 1 {
            return;
        }
        let object = self.object_ref(card);
        let definition = self.state.objects[card as usize].card;
        let mut choices = VecDeque::new();
        let mut mandatory = Vec::new();
        let world = self.characteristic_query();
        for &id in self.draw_rule_sources().iter() {
            if !self.on_battlefield(id) || self.state.objects[id as usize].controller != player {
                continue;
            }
            let source = self.object_ref(id);
            let card = world.recipe(id).definition;
            for (index, group) in card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    let kind = match *fragment {
                        StaticAbilityFragment::HandMiracle { filter, ability }
                            if world.printed_abilities_available(id) =>
                        {
                            // Keep a private slot even when its filter rejects the hidden card.
                            let grant = filter.matches(definition).then(|| {
                                (
                                    AttachmentTriggerView {
                                        grantor: source,
                                        granting_card: card,
                                        recipient: object,
                                        defender: None,
                                        static_origin: None,
                                        granted: true,
                                        origin: world.object_view(id).copied_grant_origin(),
                                    },
                                    ability,
                                )
                            });
                            RevealKind::Miracle(grant)
                        }
                        StaticAbilityFragment::RevealFirstOwnTurnDraw { land, nonland }
                            if self.state.active == player
                                && world.continuous_group_available(source, index, group) =>
                        {
                            mandatory.push((source, land, nonland));
                            continue;
                        }
                        StaticAbilityFragment::RevealFirstDraw { trigger }
                            if world.continuous_group_available(source, index, group) =>
                        {
                            RevealKind::FirstDraw { source, trigger }
                        }
                        _ => continue,
                    };
                    choices.push_back(RevealChoice {
                        player,
                        object,
                        kind,
                    });
                }
            }
        }
        // Public evidence must already be visible at any independent optional
        // reveal prompt. The queued abilities wait for the normal trigger boundary.
        if !mandatory.is_empty() {
            self.remember_public_hand(object);
            let recipe = self.copiable_recipe(object);
            let is_land = recipe.kinds() & crate::cards::LAND_KIND != 0;
            for (source, land, nonland) in mandatory {
                let trigger = if is_land { land } else { nonland };
                self.queue_revealed_first_draw(source, trigger, object, recipe);
            }
        }
        if let Some(choice) = choices.pop_front() {
            let state = self.state.miracle.get_or_insert_default();
            debug_assert!(state.choice.is_none() && state.remaining_choices.is_empty());
            state.choice = Some(choice);
            state.remaining_choices = choices;
            self.state.pending = Pending::MiracleReveal { player };
        }
    }
    pub(super) fn draw_many_interruptible(&mut self, player: Player, amount: u128) {
        self.draw_requests(player, amount, None);
    }
    pub(super) fn draw_from_program(&mut self, player: Player, amount: u128, item: &SpellView) {
        let cycled = match (item.kind, item.source) {
            (StackKind::ActivatedAbility { ability }, Some(source))
                if source.card.activation(ability).cycling =>
            {
                Some((source.object, source.facts.kinds))
            }
            _ => None,
        };
        self.perform_draw_request(DrawRequest {
            player,
            amount,
            original_player: player,
            followup: None,
            batch_checked: false,
            applied: Default::default(),
            cycled,
        });
    }
    pub(super) fn draw_then_lose_life(&mut self, player: Player, amount: u128) {
        let life = i128::try_from(amount).capacity("life quantity representation exhausted");
        self.draw_requests(player, amount, None);
        if self.draw_paused() {
            self.state
                .miracle
                .get_or_insert_default()
                .draws
                .push_back(DrawTask::LoseLife(player, life));
        } else {
            self.lose_life(player, life);
        }
    }
    pub(super) fn draw_remembering_objects(&mut self, player: Player, amount: u16, item_id: u64) {
        self.draw_requests(
            player,
            u128::from(amount),
            Some((item_id, DrawFollowup::RememberObject)),
        );
    }
    pub(super) fn draw_many_recording(&mut self, player: Player, amount: u128, item_id: u64) {
        self.draw_requests(player, amount, Some((item_id, DrawFollowup::Remember)));
    }
    pub(super) fn draw_reveal_and_remove_source_loyalty(&mut self, item: &SpellView) {
        self.draw_requests(
            item.controller,
            1,
            Some((item.id, DrawFollowup::RevealAndRemoveSourceLoyalty)),
        );
    }
    pub(super) fn draw_then_discard_if_drew(
        &mut self,
        player: Player,
        amount: u128,
        item_id: u64,
        discard: u16,
    ) {
        self.draw_requests(
            player,
            amount,
            Some((item_id, DrawFollowup::Discard(discard))),
        );
    }
    fn draw_requests(
        &mut self,
        player: Player,
        amount: u128,
        followup: Option<(u64, DrawFollowup)>,
    ) {
        self.perform_draw_request(DrawRequest {
            player,
            amount,
            original_player: player,
            followup,
            batch_checked: false,
            cycled: None,
            applied: Default::default(),
        });
    }
    fn draw_paused(&self) -> bool {
        self.miracle_choice_pending() || self.cycling_cast_pending()
    }

    fn perform_draw_request(&mut self, request: DrawRequest) {
        if request.amount == 0 || self.state.outcome.is_some() {
            return;
        }
        if self.draw_paused() {
            self.state
                .miracle
                .get_or_insert_default()
                .draws
                .push_back(DrawTask::Draw(request));
            return;
        }
        // Ordinary single draws need no heap-backed continuation.
        self.process_draw_batch(request);
        self.drain_draws();
        if self
            .state
            .miracle
            .as_deref()
            .is_some_and(|state| *state == MiracleState::default())
        {
            self.state.miracle = None;
        }
    }

    fn drain_draws(&mut self) {
        while self.state.outcome.is_none() && !self.draw_paused() {
            let Some(task) = self
                .state
                .miracle
                .as_mut()
                .and_then(|s| s.draws.pop_front())
            else {
                break;
            };
            match task {
                DrawTask::Draw(request) => self.process_draw_batch(request),
                DrawTask::LoseLife(player, life) => self.lose_life(player, life),
            }
        }
    }

    /// Expand just one individual event. The rest of its batch is already
    /// queued behind it. CR 121.6b requires the entire replacement, including
    /// post-draw life loss and any pauses, to finish before the next sibling.
    fn queue_draw_change(&mut self, mut request: DrawRequest, change: DrawChange) {
        debug_assert_eq!(request.amount, 1);
        request.replace_exact_draw();
        request.applied.push(change);
        request.batch_checked = false;
        let draws = &mut self.state.miracle.get_or_insert_default().draws;
        match change {
            DrawChange::Additional(_) | DrawChange::Double(_) => request.amount = 2,
            DrawChange::EmptyHand(_) => {
                draws.push_front(DrawTask::LoseLife(request.player, 1));
                request.amount = 2;
            }
            DrawChange::Redirect(_) => request.player = request.player.other(),
        }
        draws.push_front(DrawTask::Draw(request));
    }

    fn draw_order_for(&self, request: DrawRequest) -> DrawOrder {
        use StaticAbilityFragment as F;
        let player = request.player;
        let hand = self.hand_count(player);
        let exempt = self.first_in_own_draw_step(player);
        let empty = self.top_library_card(player).is_none();
        let mut seen = linear::IdSet::default();
        for &change in &request.applied {
            seen.insert(change.key());
        }
        let mut order = DrawOrder {
            additional: Default::default(),
            doublers: Default::default(),
            empty_hand: Default::default(),
            redirects: Default::default(),
            substitutions: self
                .draw_substitution_sources(
                    player,
                    if player == request.original_player {
                        request.cycled
                    } else {
                        None
                    },
                )
                .into(),
            win_empty: self.empty_draw_win_sources(player).into(),
            skip_empty: if empty {
                self.skip_empty_draw_sources(player).collect()
            } else {
                Default::default()
            },
            request,
        };
        let world = self.characteristic_query();
        let mut empty_hand_loss = [false; 2];
        for &id in self.draw_rule_sources().iter() {
            if !self.on_battlefield(id) {
                continue;
            }
            let source = self.object_ref(id);
            let controller = self.state.objects[id as usize].controller;
            let own = controller == player;
            let card = world.recipe(id).definition;
            for (index, group) in card.static_ability_groups().iter().enumerate() {
                for &fragment in group.fragments {
                    let change = match fragment {
                        F::DoubleDraw if own => DrawChange::Double(source),
                        F::DoubleDrawExceptFirst if own && !exempt => DrawChange::Double(source),
                        F::ConditionalDoubleDraw(condition)
                            if own && self.stat_value(condition, source, player) != 0 =>
                        {
                            DrawChange::Double(source)
                        }
                        F::AdditionalDrawWithAtMostOneCard
                            if own && hand <= 1 && !order.request.batch_checked =>
                        {
                            DrawChange::Additional(source)
                        }
                        F::DoubleDrawAndLoseOneLifeWithEmptyHand
                            if self.hand_count(controller) == 0 =>
                        {
                            DrawChange::EmptyHand(source)
                        }
                        F::ReplaceOpponentDrawExceptFirstWithOwnDraw if !own && !exempt => {
                            DrawChange::Redirect(source)
                        }
                        _ => continue,
                    };
                    if !world.continuous_group_available(source, index, group)
                        || !seen.insert(change.key())
                    {
                        continue;
                    }
                    match change {
                        DrawChange::Double(_) => order.doublers.push(source),
                        DrawChange::Additional(_) => order.additional.push(source),
                        DrawChange::EmptyHand(_) => {
                            empty_hand_loss[controller.index()] = true;
                            if own {
                                order.empty_hand.push(source);
                            }
                        }
                        DrawChange::Redirect(_) => order.redirects.push(source),
                    }
                }
            }
        }
        // CR 121.2a. Modify a multi-card instruction as a whole before
        // considering individual replacements. A single draw can instead
        // present an ordering choice against these same effects.
        if order.request.amount > 1 && !order.request.batch_checked {
            if !order.additional.is_empty() {
                order.request.replace_exact_draw();
                order.request.amount = order
                    .request
                    .amount
                    .checked_add(order.additional.len() as u128)
                    .capacity("draw replacement quantity exhausted");
                for &source in &order.additional {
                    order.request.applied.push(DrawChange::Additional(source));
                }
                order.additional = Default::default();
            }
            order.request.batch_checked = true;
        }
        // Coalesce the inert tail of an enormous batch. A redirect can use
        // either library and either player's one-shots. A replacement that
        // loses life is observable even if neither library has any cards.
        let can_lose_life = empty_hand_loss[player.index()]
            || !order.redirects.is_empty() && empty_hand_loss[player.other().index()];
        if !can_lose_life && order.request.amount > 1 {
            let libraries = self
                .state
                .players
                .iter()
                .map(|p| p.library.len() as u128)
                .sum::<u128>();
            let one_shots = self
                .state
                .miracle
                .as_ref()
                .map_or(0, |s| s.exile_replacements.len());
            order.request.amount = order.request.amount.min(libraries + one_shots as u128 + 1);
        }
        order
    }

    fn process_draw_batch(&mut self, request: DrawRequest) {
        let player = request.player;
        // CR 614.17. Check before every individual draw, including draws
        // introduced by a replacement and draws made by a different player.
        if self.draws_prohibited(player) {
            return;
        }
        let mut order = self.draw_order_for(request);
        let terminal = order.substitutions.len() + order.win_empty.len();
        let special = order.empty_hand.len() + order.redirects.len();
        let counts = order.additional.len() + order.doublers.len();
        if terminal + special == 0 && self.top_library_card(player).is_none() {
            // Count-only changes cannot affect a skipped draw. Preserve the
            // existing order prompt for competing effects on an unprotected draw.
            if !order.skip_empty.is_empty() {
                return;
            }
            if order.additional.is_empty() || order.doublers.is_empty() {
                self.draw_one_unreplaced_object(player);
                return;
            }
        }
        let remaining = order.request.amount - 1;
        if remaining != 0 {
            order.request.amount = 1;
            self.state
                .miracle
                .get_or_insert_default()
                .draws
                .push_front(DrawTask::Draw(DrawRequest {
                    amount: remaining,
                    ..order.request.clone()
                }));
        }
        if (terminal + special > 0 && terminal + special + counts + order.skip_empty.len() > 1)
            || (!order.additional.is_empty() && !order.doublers.is_empty())
        {
            self.offer_draw_order(order);
            return;
        }
        if let Some(&substitution) = order.substitutions.first() {
            self.replace_draw(player, substitution);
            return;
        }
        if !order.win_empty.is_empty() {
            self.try_win_game(player);
            return;
        }
        // Identical ordinary doublers commute. Apply just one now so that
        // later children see updated draw-step history and replacement choices.
        let change = order
            .additional
            .first()
            .copied()
            .map(DrawChange::Additional)
            .or_else(|| order.doublers.first().copied().map(DrawChange::Double))
            .or_else(|| order.empty_hand.first().copied().map(DrawChange::EmptyHand))
            .or_else(|| order.redirects.first().copied().map(DrawChange::Redirect));
        let request = order.request;
        if let Some(change) = change {
            self.queue_draw_change(request, change);
            return;
        }
        if let Some(object) = self.draw_one_unreplaced_object(player)
            && player == request.original_player
            && let Some((id, followup)) = request.followup
        {
            let completion = DrawCompletion {
                player,
                object,
                resolution: id,
                followup,
            };
            if self.miracle_choice_pending() {
                self.state
                    .miracle
                    .as_mut()
                    .or_rollback("first draw reveal")
                    .after_reveal = Some(completion);
            } else {
                self.complete_draw_followup(completion);
            }
        }
    }

    fn complete_draw_followup(&mut self, draw: DrawCompletion) {
        let resolution = self
            .state
            .resolving
            .as_mut()
            .or_rollback("draw followup resolution");
        assert_eq!(
            resolution.item.id, draw.resolution,
            "draw followup resolution"
        );
        match draw.followup {
            DrawFollowup::RememberObject => {
                resolution
                    .remembered_objects
                    .get_or_insert_default()
                    .push(draw.object);
            }
            DrawFollowup::Remember => {
                let count = resolution
                    .remembered_draws
                    .as_mut()
                    .or_rollback("remembered draw count");
                *count = count
                    .checked_add(1)
                    .capacity("remembered draw count exhausted");
            }
            DrawFollowup::Discard(count) => {
                resolution.discards[draw.player.index()] = usize::from(count);
            }
            DrawFollowup::RevealAndRemoveSourceLoyalty => {
                let source = resolution.item.source.map(|source| source.object);
                self.remember_public_hand(draw.object);
                if let Some(source) = source
                    && self.on_battlefield(source.card)
                    && self.object_ref(source.card) == source
                {
                    let value = self.state.objects[draw.object.card as usize]
                        .card
                        .front_face()
                        .fixed_mana_value();
                    let kind = CounterKind::Loyalty;
                    let amount = value.min(self.counter_count(source.card, kind));
                    if amount != 0 {
                        self.pay_counters(source.card, &Counters::of(kind, amount));
                    }
                }
            }
        }
    }

    pub(super) fn draw_replacement_view(&self) -> Option<DrawReplacementView> {
        let order = self.state.miracle.as_ref()?.draw_order.as_ref()?;
        Some(DrawReplacementView {
            player: order.request.player,
            additional_sources: order.additional.to_vec(),
            doubling_sources: order.doublers.to_vec(),
            empty_hand_sources: order.empty_hand.to_vec(),
            redirect_sources: order.redirects.to_vec(),
            exile_sources: order
                .substitutions
                .iter()
                .filter_map(|offer| match offer {
                    DrawSubstitution::Next(source) => Some(*source),
                    _ => None,
                })
                .collect(),
            persistent_exile_sources: order
                .substitutions
                .iter()
                .filter_map(|offer| match offer {
                    DrawSubstitution::Each { source, amount } => Some((*source, *amount)),
                    _ => None,
                })
                .collect(),
            face_down_exile_sources: order
                .substitutions
                .iter()
                .filter_map(|offer| match offer {
                    DrawSubstitution::LinkedFaceDown(source) => Some(*source),
                    _ => None,
                })
                .collect(),
            cycling_exile_sources: order
                .substitutions
                .iter()
                .filter_map(|offer| match offer {
                    DrawSubstitution::Cycling { source, kinds } => Some((*source, *kinds)),
                    _ => None,
                })
                .collect(),
            look_sources: order
                .substitutions
                .iter()
                .filter_map(|offer| match offer {
                    DrawSubstitution::Look(source) => Some(*source),
                    _ => None,
                })
                .collect(),
            skip_empty_sources: order.skip_empty.to_vec(),
            win_empty_sources: order.win_empty.to_vec(),
        })
    }
    pub(super) fn choose_draw_substitution(&mut self, source: DrawSubstitution) {
        let order = self
            .state
            .miracle
            .as_mut()
            .or_rollback("miracle choice")
            .draw_order
            .take()
            .or_rollback("draw order");
        self.replace_draw(order.request.player, source);
        self.finish_pending_draws();
    }
    pub(super) fn choose_skip_empty_draw_replacement(&mut self) {
        self.state
            .miracle
            .as_mut()
            .or_rollback("miracle choice")
            .draw_order
            .take()
            .or_rollback("draw order");
        self.finish_pending_draws();
    }
    pub(super) fn choose_win_empty_draw_replacement(&mut self, source: ObjectRef) {
        let order = self
            .state
            .miracle
            .as_mut()
            .or_rollback("draw order")
            .draw_order
            .take()
            .or_rollback("draw order");
        assert!(
            order.win_empty.contains(&source),
            "offered empty-library replacement"
        );
        self.try_win_game(order.request.player);
        self.finish_pending_draws();
    }

    pub(super) fn choose_draw_replacement(&mut self, source: ObjectRef) {
        let order = self
            .state
            .miracle
            .as_ref()
            .and_then(|s| s.draw_order.as_ref())
            .or_rollback("draw order");
        let change = if order.doublers.contains(&source) {
            DrawChange::Double(source)
        } else {
            DrawChange::Additional(source)
        };
        self.choose_draw_change(change);
    }

    pub(super) fn choose_draw_change(&mut self, change: DrawChange) {
        let order = self
            .state
            .miracle
            .as_mut()
            .or_rollback("miracle choice")
            .draw_order
            .take()
            .or_rollback("draw order");
        self.queue_draw_change(order.request, change);
        self.finish_pending_draws();
    }
    pub(super) fn defer_draw_protection(
        &mut self,
        objects: Vec<CardId>,
        source: ObjectRef,
    ) -> bool {
        if !self.miracle_choice_pending() {
            return false;
        }
        self.state
            .miracle
            .as_mut()
            .or_rollback("miracle choice")
            .protection
            .push(Protection {
                objects: objects.into(),
                source,
            });
        true
    }
    pub(super) fn choose_first_draw_reveal(&mut self, reveal: bool) {
        let choice = self
            .state
            .miracle
            .as_mut()
            .or_rollback("miracle choice")
            .choice
            .take()
            .or_rollback("pending choice");
        if reveal {
            self.remember_public_hand(choice.object);
            match choice.kind {
                RevealKind::Miracle(grant) => {
                    let (grant, ability) = grant.or_rollback("grant");
                    let mut source = self.cast_preview(
                        choice.player,
                        choice.object.card,
                        Zone::Hand,
                        choice.object,
                        0,
                        [0; 6],
                    );
                    source.cast = None;
                    self.queue_granted_spell_trigger(&source, grant, ability);
                }
                RevealKind::FirstDraw { source, trigger } => {
                    let recipe = self.copiable_recipe(choice.object);
                    if recipe.kinds() & (crate::cards::INSTANT_KIND | crate::cards::SORCERY_KIND)
                        != 0
                    {
                        self.queue_revealed_first_draw(source, trigger, choice.object, recipe);
                    }
                }
            }
        }
        // Every grant gets its own immediate reveal choice. Do not resume the
        // enclosing draw or put triggers on the stack between these choices.
        let state = self.state.miracle.as_mut().or_rollback("miracle choice");
        if let Some(next) = state.remaining_choices.pop_front() {
            state.choice = Some(next);
            return;
        }
        if let Some(completion) = state.after_reveal.take() {
            self.complete_draw_followup(completion);
        }
        self.finish_pending_draws();
    }
    fn queue_revealed_first_draw(
        &mut self,
        source: ObjectRef,
        trigger: u16,
        object: ObjectRef,
        recipe: CopyRecipe,
    ) {
        let provider = self.object_view(source.card);
        if provider.reference == source && self.queue_trigger(&provider, usize::from(trigger)) {
            self.state.pending_trigger_mut().event_object = Some(Box::new(EventObjectView {
                object,
                facts: EventObjectFacts::RevealedDraw(recipe),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            }));
        }
    }

    pub(super) fn offer_revealed_draw_copy_cast(
        &mut self,
        item: &SpellView,
        generic_reduction: u32,
    ) -> bool {
        let Some(event) = &item.event_object else {
            return false;
        };
        let EventObjectFacts::RevealedDraw(recipe) = event.facts else {
            return false;
        };
        let copy = self.allocate_card_copy_in_zone(recipe.definition, item.controller, Zone::Hand);
        self.set_copy_recipe(copy, recipe);
        self.remember_public_hand(copy);
        self.offer_cards_with_paid_rules(
            item.controller,
            Zone::Hand,
            vec![copy],
            Some(1),
            0,
            ResolutionPaidCast {
                generic_reduction,
                ..ResolutionPaidCast::default()
            },
        );
        if self.visit_resolution_casts(item.controller, &mut |action| {
            !matches!(action, Action::FinishResolutionCasts)
        }) {
            return true;
        }
        self.finish_resolution_free_casts();
        false
    }

    fn cycling_cast_pending(&self) -> bool {
        self.state
            .miracle
            .as_ref()
            .is_some_and(|state| state.cycling_cast)
    }

    /// Only resume after the exact uncast exiles have been put back.
    pub(super) fn resume_cycling_draws(&mut self) -> bool {
        if !self.cycling_cast_pending() || self.state.resolution_free_casts.is_some() {
            return false;
        }
        self.state
            .miracle
            .as_mut()
            .or_rollback("miracle choice")
            .cycling_cast = false;
        self.finish_pending_draws();
        true
    }

    fn finish_pending_draws(&mut self) {
        self.drain_draws();
        if self.state.outcome.is_some() {
            self.state.miracle = None;
            self.state.resolving = None;
            return;
        }
        if self.draw_paused() {
            return;
        }
        let state = self.state.miracle.as_mut().or_rollback("miracle choice");
        let protection = std::mem::take(&mut state.protection);
        if state.exile_replacements.is_empty() {
            self.state.miracle = None;
        }
        for row in protection {
            self.grant_keyword_effects(&row.objects, row.source, Keywords::INDESTRUCTIBLE);
        }
        if self.state.resolving.is_some() {
            self.run_program();
        } else {
            self.give_priority();
        }
    }
    pub(super) fn offer_miracle_cast(&mut self, item: &SpellView, cost: ManaCost) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        if self.object_ref(source.id) != source.object
            || self.state.objects[source.id as usize].zone != Zone::Hand
        {
            return false;
        }
        self.offer_resolution_casts(ResolutionFreeCasts {
            alternative_cost: Some(cost),
            ..ResolutionFreeCasts::new(item.controller, Zone::Hand, vec![source.object], None)
        });
        true
    }
}
