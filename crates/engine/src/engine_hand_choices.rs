//! Private subset revelation, captured-controller choices and exact temporary exile.
use super::*;
use crate::cards::SearchFilter;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum HandChoiceKind {
    ChooseForManaValueGuess {
        player: Player,
        greater_than: u64,
    },
    LookOnly,
    LookDiscardDraw,
    LookDiscardNonland,
    LookDiscard,
    DiscardRevealedNonlandOrMoveExile,
    LookMayExileUntilSourceLeaves,
    ExileOwnWithCountdown {
        kinds: u16,
        counter: CounterKind,
        amount: u16,
        generic_reduction: u32,
    },
    RevealOptional {
        subtype: &'static str,
    },
    RevealSubtypeReflexive {
        subtype: &'static str,
        ability: u16,
    },
    DeployCreatures,
    DeployLands,
    DeployPermanents,
    DeployFaceDownArtifacts,
    RevealSubset,
    RevealSubsetForControlledCast,
    ExileRevealedForControlledCast,
    DiscardRevealed,
    DiscardRevealedManaValuePartition {
        maximum: u64,
        choosing_high: bool,
    },
    DiscardRevealedNonlegendaryNonland,
    /// Mandatory one-card choice from a publicly revealed hand, using a positive kind union.
    DiscardRevealedKinds {
        kinds: u16,
    },
    MayDiscardRevealedNonland,
    MayDiscardRevealedKinds {
        kinds: u16,
    },
    /// Permanent unlinked exile; source departure cannot revoke the choice or its result.
    ExileRevealedKinds {
        kinds: u16,
    },
    ExileRevealedKindsOfColors {
        kinds: u16,
        colors: u8,
    },
    ExileRevealedManaValueAtLeast(u64),
    /// A required choice from the revealed hand, with an exact source-linked return.
    ExileRevealedKindsUntilSourceLeaves {
        kinds: u16,
    },
    /// Mandatory targeted-hand choice, excluding every card with any of these kinds.
    ExileRevealedExceptKindsUntilSourceLeaves {
        excluded: u16,
    },
    /// Mandatory sequential choices from one player's two zones, followed by one exile event.
    ExileHandThenGraveyard {
        kinds: u16,
        zone: Zone,
    },
    /// Mandatory permanent unlinked exile of a card with no land type.
    ExileRevealedNonland,
    ExileNonlandFromHandOrGraveyard,
    ExileRevealedNonlandOrAnyGraveyardCard,
    ExileRevealedNonlandRemember,
    MayExileNonlandThenExileOwnUnlessColor(ChoiceColor),
    LookMayExileNonlandWithPlaySurcharge(std::num::NonZeroU32),
    LookMayExileNonlandThenVictimDraw,
    ExileRevealedNonlandCast,
    ExileRevealedNonlandReward {
        maximum: u64,
        token: Card,
    },
    ExileRevealedOrCreature,
    ExileRevealedLinked,
    ExileRevealedLinkedForReturn,
    ExileRevealedLinkedOptional,
    DiscardNonlandReflexive {
        ability: u16,
    },
    DiscardAnyReflexive {
        ability: u16,
    },
    /// Choose a controlled permanent of the requested subtype or reveal a hand card.
    Behold,
    /// Optional resolution cost; decline skips the instruction's following block.
    BeholdOptional {
        subtype: &'static str,
    },
}
impl HandChoiceKind {
    fn optional(self) -> bool {
        matches!(
            self,
            Self::LookOnly
                | Self::ExileOwnWithCountdown { .. }
                | Self::ExileRevealedOrCreature
                | Self::ExileRevealedLinkedOptional
                | Self::DiscardNonlandReflexive { .. }
                | Self::DiscardAnyReflexive { .. }
                | Self::Behold
                | Self::BeholdOptional { .. }
                | Self::LookDiscardDraw
                | Self::LookDiscardNonland
                | Self::MayDiscardRevealedKinds { .. }
                | Self::MayDiscardRevealedNonland
                | Self::MayExileNonlandThenExileOwnUnlessColor(_)
                | Self::DiscardRevealedNonlandOrMoveExile
                | Self::LookMayExileUntilSourceLeaves
                | Self::LookMayExileNonlandWithPlaySurcharge(_)
                | Self::LookMayExileNonlandThenVictimDraw
                | Self::RevealOptional { .. }
                | Self::RevealSubtypeReflexive { .. }
        )
    }
}
/// The player answers whether the privately chosen card's mana value is
/// strictly greater than the threshold. ChooseOptional { accept: true } means yes.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaValueGuessView {
    pub player: Player,
    pub greater_than: u64,
    /// Visible only to the choosing player and anyone controlling their decisions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<ObjectRef>,
    pub guessed_greater: Option<bool>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct HandChoiceView {
    pub kind: HandChoiceKind,
    pub actor: Player,
    pub victim: Option<Player>,
    pub required: usize,
    pub selected: Vec<ObjectRef>,
    pub candidates: Vec<ObjectRef>,
    pub optional: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inspected_cards: Option<Vec<ObjectView>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HandInteraction {
    kind: HandChoiceKind,
    actor: Player,
    controller: Player,
    victim: Option<Player>,
    source: ObjectRef,
    required: usize,
    selected: legality_work::Rows<ObjectRef>,
    candidates: legality_work::Rows<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl HandInteraction {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + (self.selected.len() + self.candidates.len()) * std::mem::size_of::<ObjectRef>()
    }
}
/// Collect exact non-targeting behold witnesses in an actual or projected world.
/// Objects in the simultaneous entry batch are not yet on the battlefield.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn behold_candidates<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    subtype: &str,
    entering: &[ObjectRef],
) -> Vec<ObjectRef> {
    let mut candidates = Vec::new();
    visit_subtype_witnesses(world, actor, subtype, entering, true, None, |object| {
        candidates.push(object);
        false
    });
    candidates
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn visit_subtype_witnesses<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    subtype: &str,
    excluded: &[ObjectRef],
    allow_battlefield: bool,
    requested: Option<ObjectRef>,
    mut emit: impl FnMut(ObjectRef) -> bool,
) -> bool {
    let excluded = linear::IdSet::objects(excluded);
    for index in 0..world.game().state.objects.len() {
        let id = index as CardId;
        let object = world.object(id);
        let reference = world.reference(id);
        if requested.is_some_and(|r| r != reference)
            || excluded.contains(linear::identity(Some(reference)))
        {
            continue;
        }
        let matches = match object.zone {
            Zone::Battlefield if allow_battlefield => {
                object.controller == actor && world.subtypes(id).has(world.definition(id), subtype)
            }
            Zone::Hand => {
                object.owner == actor
                    && object.is_card()
                    && world.subtypes(id).has(world.definition(id), subtype)
            }
            _ => false,
        };
        if matches && emit(reference) {
            return true;
        }
    }
    false
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn revealed_discard_eligible(
        &self,
        id: CardId,
        excluded_kinds: u16,
        minimum: u64,
        maximum: Option<u64>,
    ) -> bool {
        if self.state.objects[id as usize].card.kind_mask() & excluded_kinds != 0 {
            return false;
        }
        (minimum == 0 && maximum.is_none()) || {
            let value = self.object_mana_value(id);
            value >= minimum && maximum.is_none_or(|limit| value <= limit)
        }
    }

    pub(super) fn start_optional_behold(&mut self, item: &SpellView, subtype: &'static str) {
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::BeholdOptional { subtype },
            actor: item.controller,
            controller: item.controller,
            victim: Some(item.controller),
            source: item.source.or_rollback("resolving behold source").object,
            required: 0,
            selected: Default::default(),
            // The choice still exists with no witness; pacing cannot disclose
            // whether an otherwise hidden hand contains the requested quality.
            candidates: behold_candidates(self, item.controller, subtype, &[]).into(),
        });
    }
    pub(super) fn start_behold_search_result(
        &mut self,
        item: &SpellView,
        subtype: &'static str,
    ) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let candidates = behold_candidates(self, item.controller, subtype, &[]);
        if candidates.is_empty() {
            self.state.active_resolution_mut().search_result = None;
            return false;
        }
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::Behold,
            actor: item.controller,
            controller: item.controller,
            victim: Some(item.controller),
            source: source.object,
            required: 0,
            selected: Default::default(),
            candidates: candidates.into(),
        });
        true
    }
    pub(super) fn exact_hand(&self, victim: Player) -> Vec<ObjectRef> {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.zone == Zone::Hand && o.owner == victim && o.is_card())
            .map(|(i, _)| self.object_ref(i as CardId))
            .collect()
    }
    fn reveal_hand_refs(&mut self, objects: &[ObjectRef]) {
        self.remember_public_hand_batch(objects);
    }
    pub(super) fn exile_target_reveal_hand_and_exile_name_if_subtype(
        &mut self,
        item: &SpellView,
        subtype: &'static str,
    ) {
        let Some(target) = item.targets.iter().find_map(|bound| {
            bound.object.filter(|object| {
                self.on_battlefield(object.card) && self.object_ref(object.card) == *object
            })
        }) else {
            return;
        };
        let god = self.has_subtype(target.card, subtype).then(|| {
            (
                self.state.objects[target.card as usize].controller,
                self.object_name(target.card),
            )
        });
        self.move_object(target.card, Zone::Exile);
        if let Some((player, name)) = god {
            let hand = self.exact_hand(player);
            self.reveal_hand_refs(&hand);
            let matching = hand
                .into_iter()
                .filter_map(|object| {
                    crate::card_names::same_name(name, self.object_name(object.card))
                        .then_some(object.card)
                })
                .collect::<Vec<_>>();
            let events = self.move_objects_raw(&matching, Zone::Exile);
            self.finish_zone_events(&events, &[]);
        }
    }

    pub(super) fn reveal_and_exile_matching_hand_and_graveyard(
        &mut self,
        player: Player,
        matches: impl Fn(&characteristic_query::CharacteristicQuery<'_>, CardId) -> bool,
    ) {
        let hand = self.exact_hand(player);
        self.reveal_hand_refs(&hand);
        let query = self.characteristic_query();
        let cards = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.owner == player
                    && matches!(object.zone, Zone::Hand | Zone::Graveyard)
                    && object.is_card()
                    && matches(&query, id))
                .then_some(id)
            })
            .collect::<Vec<_>>();
        let events = self.move_objects_raw(&cards, Zone::Exile);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn reveal_hand_check_owned_name(
        &mut self,
        player: Player,
        name: &'static str,
    ) -> bool {
        let hand = self.exact_hand(player);
        self.reveal_hand_refs(&hand);
        // A face-down exiled card has no name even if its owner can look at it.
        let hidden = self.face_down_exile_identities();
        let query = self.characteristic_query();
        let mut found = [false; 4];
        for (index, object) in self.state.objects.iter().enumerate() {
            legality_work::relation_reads(1);
            if object.owner != player || !object.is_card() {
                continue;
            }
            let id = index as CardId;
            let zone = match object.zone {
                Zone::Hand => 0,
                Zone::Graveyard => 1,
                Zone::Battlefield => 2,
                Zone::Exile if !hidden.contains(linear::identity(Some(self.object_ref(id)))) => 3,
                _ => continue,
            };
            if !found[zone]
                && crate::card_names::same_name(
                    ability_world::CharacteristicWorld::name(&query, id),
                    name,
                )
            {
                found[zone] = true;
                if found == [true; 4] {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn reveal_hand_distinct_mana_values(&mut self, player: Player) -> usize {
        let cards = self.exact_hand(player);
        self.reveal_hand_refs(&cards);
        let query = self.characteristic_query();
        let mut values = linear::IdSet::default();
        cards
            .iter()
            .filter(|card| {
                values.insert(ability_world::CharacteristicWorld::mana_value(
                    &query, card.card,
                ))
            })
            .count()
    }

    fn set_hand_interaction(&mut self, interaction: HandInteraction) {
        let actor = interaction.actor;
        assert!(
            self.state
                .linked_choices
                .as_ref()
                .is_none_or(|s| s.hand.is_none())
        );
        self.state.linked_choices.get_or_insert_default().hand = Some(Box::new(interaction));
        self.state.pending = Pending::HandCardChoice { player: actor };
    }
    pub(super) fn start_hand_mana_value_guess(
        &mut self,
        item: &SpellView,
        greater_than: u64,
    ) -> bool {
        let candidates = self.exact_hand(item.controller);
        if candidates.is_empty() {
            return false;
        }
        let player = item.damage_event.or_rollback("damaged player").player;
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::ChooseForManaValueGuess {
                player,
                greater_than,
            },
            actor: item.controller,
            controller: item.controller,
            victim: Some(item.controller),
            source: item.source.or_rollback("combat damage source").object,
            required: 1,
            selected: Default::default(),
            candidates: candidates.into(),
        });
        true
    }

    pub(super) fn guess_hand_mana_value(&mut self, guessed_greater: bool) {
        let Pending::GuessManaValue {
            player,
            chosen,
            greater_than,
        } = self.state.pending
        else {
            unreachable!("mana value guess");
        };
        let controller = self.state.active_resolution().item.controller;
        // CR 709.4. Compare the whole card in hand, then let casting
        // permissions independently check each spell face and its costs.
        let wrong = guessed_greater != (self.object_mana_value(chosen.card) > greater_than);
        let remaining = if wrong { vec![chosen] } else { Vec::new() };
        // Always give the controller the same private decision, even when
        // there is no legal cast. Finishing it discloses neither the card
        // nor whether the guess was correct.
        self.offer_resolution_casts(ResolutionFreeCasts {
            hand_guess: Some(ManaValueGuessView {
                player,
                greater_than,
                chosen: Some(chosen),
                guessed_greater: Some(guessed_greater),
            }),
            ..ResolutionFreeCasts::new(controller, Zone::Hand, remaining, Some(1))
        });
    }

    pub(super) fn mana_value_guess_view(&self, viewer: Player) -> Option<ManaValueGuessView> {
        let (controller, mut view) = match self.state.pending {
            Pending::GuessManaValue {
                player,
                chosen,
                greater_than,
            } => (
                self.state.active_resolution().item.controller,
                ManaValueGuessView {
                    player,
                    greater_than,
                    chosen: Some(chosen),
                    guessed_greater: None,
                },
            ),
            Pending::ResolutionCasts { player } => (
                player,
                self.state.resolution_free_casts.as_ref()?.hand_guess?,
            ),
            _ => return None,
        };
        if !self.shares_information(viewer, controller) {
            view.chosen = None;
        }
        Some(view)
    }

    pub(super) fn start_private_hand_discard(
        &mut self,
        item: &SpellView,
        instruction: Instruction,
    ) -> bool {
        let Some(victim) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        let candidates = self.exact_hand(victim);
        let kind = if self.resolution_discard_or_sacrifice_prohibited(victim)
            || (instruction == Instruction::LookTargetHandDiscard && candidates.is_empty())
        {
            HandChoiceKind::LookOnly
        } else {
            match instruction {
                Instruction::LookTargetHandMayDiscardNonland => HandChoiceKind::LookDiscardNonland,
                Instruction::LookTargetHandMayDiscardThenDraw => HandChoiceKind::LookDiscardDraw,
                Instruction::LookTargetHandDiscard => HandChoiceKind::LookDiscard,
                _ => unreachable!("private hand discard"),
            }
        };
        self.set_hand_interaction(HandInteraction {
            kind,
            actor: item.controller,
            controller: item.controller,
            victim: Some(victim),
            source: item.source.or_rollback("object-backed hand choice").object,
            required: usize::from(!kind.optional()),
            selected: Default::default(),
            candidates: candidates.into(),
        });
        true
    }
    pub(super) fn start_private_hand_look(&mut self, item: &SpellView, players: PlayerSet) -> bool {
        let Some(victim) = self.program_players(players, item).next() else {
            return false;
        };
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::LookOnly,
            actor: item.controller,
            controller: item.controller,
            victim: Some(victim),
            source: item.source.or_rollback("object-backed hand look").object,
            required: 0,
            selected: Default::default(),
            candidates: self.exact_hand(victim).into(),
        });
        true
    }
    pub(super) fn start_reveal_discard_or_move_exile(&mut self, item: &SpellView) -> bool {
        let Some(victim) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        let candidates = self.exact_hand(victim);
        self.reveal_hand_refs(&candidates);
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::DiscardRevealedNonlandOrMoveExile,
            actor: item.controller,
            controller: item.controller,
            victim: Some(victim),
            source: item.source.or_rollback("hand reveal source").object,
            required: 0,
            selected: Default::default(),
            candidates: candidates.into(),
        });
        true
    }
    pub(super) fn start_private_hand_exile_until_source_leaves(
        &mut self,
        item: &SpellView,
    ) -> bool {
        let Some(victim) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::LookMayExileUntilSourceLeaves,
            actor: item.controller,
            controller: item.controller,
            victim: Some(victim),
            source: item.source.or_rollback("hand inspection source").object,
            required: 0,
            selected: Default::default(),
            candidates: self.exact_hand(victim).into(),
        });
        true
    }

    pub(super) fn start_player_exiles_hand_card(
        &mut self,
        item: &SpellView,
        victim: Player,
    ) -> bool {
        let players = if victim == item.controller {
            PlayerSet::Controller
        } else {
            PlayerSet::Opponent
        };
        self.start_effect_choice(
            item,
            EffectChoiceKind::ExileFromHand,
            players,
            SacrificeFilter::ANY,
            1,
            None,
        )
    }

    pub(super) fn start_exile_hand_countdown(
        &mut self,
        item: &SpellView,
        kinds: u16,
        counter: CounterKind,
        amount: u16,
        generic_reduction: u32,
    ) {
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::ExileOwnWithCountdown {
                kinds,
                counter,
                amount,
                generic_reduction,
            },
            actor: item.controller,
            controller: item.controller,
            victim: Some(item.controller),
            source: item.source.or_rollback("countdown source").object,
            required: 0,
            selected: Default::default(),
            candidates: self.exact_hand(item.controller).into(),
        });
    }

    pub(super) fn start_optional_hand_reveal(&mut self, item: &SpellView, subtype: &'static str) {
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::RevealOptional { subtype },
            actor: item.controller,
            controller: item.controller,
            victim: Some(item.controller),
            source: item.source.or_rollback("hand reveal source").object,
            required: 0,
            selected: Default::default(),
            candidates: self.exact_hand(item.controller).into(),
        });
    }

    pub(super) fn start_revealed_hand_discard(
        &mut self,
        item: &SpellView,
        count: u16,
        subtypes: &[&str],
    ) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let Some(victim) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        let mut hand = self.exact_hand(victim);
        self.reveal_hand_refs(&hand);
        if self.resolution_discard_or_sacrifice_prohibited(victim) {
            return false;
        }
        if !subtypes.is_empty() {
            hand.retain(|r| subtypes.iter().any(|s| self.has_subtype(r.card, s)));
        }
        let required = usize::from(count).min(hand.len());
        if required == 0 {
            return false;
        }
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::DiscardRevealed,
            actor: item.controller,
            controller: item.controller,
            victim: Some(victim),
            source: source.object,
            required,
            selected: Default::default(),
            candidates: hand.into(),
        });
        true
    }
    pub(super) fn start_revealed_hand_mana_value_discard(
        &mut self,
        item: &SpellView,
        maximum: u64,
    ) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let Some(victim) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        let hand = self.exact_hand(victim);
        self.reveal_hand_refs(&hand);
        if self.resolution_discard_or_sacrifice_prohibited(victim) {
            return false;
        }
        let mut groups = [false; 2];
        for &object in &hand {
            if let Some(high) = self.revealed_mana_value_discard_group(object, maximum) {
                groups[usize::from(high)] = true;
                if groups == [true; 2] {
                    break;
                }
            }
        }
        let [low, high] = groups;
        if !(low || high) {
            return false;
        }
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::DiscardRevealedManaValuePartition {
                maximum,
                choosing_high: !low,
            },
            actor: item.controller,
            controller: item.controller,
            victim: Some(victim),
            source: source.object,
            required: usize::from(low) + usize::from(high),
            selected: Default::default(),
            candidates: hand.into(),
        });
        true
    }

    fn revealed_mana_value_discard_group(&self, object: ObjectRef, maximum: u64) -> Option<bool> {
        if self.object_mana_value(object.card) > maximum {
            Some(true)
        } else {
            (!self.state.objects[object.card as usize].card.is_land()).then_some(false)
        }
    }

    pub(super) fn start_hand_subset_discard(
        &mut self,
        item: &SpellView,
        amount: AmountValue,
    ) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let Some(victim) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        let hand = self.exact_hand(victim);
        let required = self.item_amount(amount, item).min(hand.len() as u128) as usize;
        if required == 0 {
            return false;
        }
        let mut interaction = HandInteraction {
            kind: HandChoiceKind::RevealSubset,
            actor: victim,
            controller: item.controller,
            victim: Some(victim),
            source: source.object,
            required,
            selected: Default::default(),
            candidates: hand.into(),
        };
        if interaction.candidates.len() == required {
            self.reveal_hand_refs(&interaction.candidates);
            if self.resolution_discard_or_sacrifice_prohibited(victim) {
                return false;
            }
            interaction.kind = HandChoiceKind::DiscardRevealed;
            interaction.actor = item.controller;
            interaction.required = 1;
        }
        self.set_hand_interaction(interaction);
        true
    }
    pub(super) fn start_hand_subset_controlled_cast(
        &mut self,
        item: &SpellView,
        amount: AmountValue,
    ) -> bool {
        if !self.start_hand_subset_discard(item, amount) {
            return false;
        }
        let hand = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .hand
            .as_mut()
            .or_rollback("hand");
        hand.kind = if hand.kind == HandChoiceKind::RevealSubset {
            HandChoiceKind::RevealSubsetForControlledCast
        } else {
            HandChoiceKind::ExileRevealedForControlledCast
        };
        true
    }
    pub(super) fn start_revealed_hand_exile(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let victim = item.targets.iter().find_map(|b| {
            if b.group == 0 {
                if let Target::Player(p) = b.target {
                    Some(p)
                } else {
                    None
                }
            } else {
                None
            }
        });
        let hand = victim.map_or_else(Vec::new, |p| self.exact_hand(p));
        self.reveal_hand_refs(&hand);
        if !self.on_battlefield(source.object.card)
            || self.object_ref(source.object.card) != source.object
        {
            return false;
        }
        let mut candidates: Vec<_> = hand
            .into_iter()
            .filter(|r| !self.state.objects[r.card as usize].card.is_land())
            .collect();
        candidates.extend(
            item.targets
                .iter()
                .filter(|b| b.group == 1 && self.same_target_object(**b))
                .filter_map(|b| b.object),
        );
        if candidates.is_empty() {
            return false;
        }
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::ExileRevealedOrCreature,
            actor: item.controller,
            controller: item.controller,
            victim,
            source: source.object,
            required: 0,
            selected: Default::default(),
            candidates: candidates.into(),
        });
        true
    }
    pub(super) fn start_optional_reflexive_discard(
        &mut self,
        item: &SpellView,
        ability: u16,
        any_number: bool,
        filter: Option<SearchFilter>,
    ) -> bool {
        let mut candidates = self.exact_hand(item.controller);
        if let Some(filter) = filter {
            candidates.retain(|object| {
                self.card_search_filter_matches(filter, item.controller, object.card)
            });
            // The optional single discard must also offer decline when only
            // private ineligible cards are in hand.
            if candidates.is_empty() && any_number {
                return false;
            }
        }
        self.set_hand_interaction(HandInteraction {
            kind: if any_number {
                HandChoiceKind::DiscardAnyReflexive { ability }
            } else {
                HandChoiceKind::DiscardNonlandReflexive { ability }
            },
            actor: item.controller,
            controller: item.controller,
            victim: Some(item.controller),
            source: item.source.or_rollback("object-backed discard").object,
            required: 0,
            selected: Default::default(),
            candidates: candidates.into(),
        });
        true
    }
    pub(super) fn start_reflexive_hand_reveal(
        &mut self,
        item: &SpellView,
        subtype: &'static str,
        ability: u16,
    ) {
        let controller = item.controller;
        let mut candidates = self.exact_hand(controller);
        candidates.retain(|object| self.has_subtype(object.card, subtype));
        self.set_hand_interaction(HandInteraction {
            kind: HandChoiceKind::RevealSubtypeReflexive { subtype, ability },
            actor: controller,
            controller,
            victim: Some(controller),
            source: item.source.or_rollback("object-backed hand reveal").object,
            required: 0,
            selected: Default::default(),
            candidates: candidates.into(),
        });
    }
    pub(super) fn start_revealed_hand_link(
        &mut self,
        item: &SpellView,
        kind: HandChoiceKind,
    ) -> bool {
        let Some(victim) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        let hand = self.exact_hand(victim);
        self.reveal_hand_refs(&hand);
        let candidates: Vec<_> = hand
            .into_iter()
            .filter(|r| !self.state.objects[r.card as usize].card.is_land())
            .collect();
        if candidates.is_empty() {
            return false;
        }
        self.set_hand_interaction(HandInteraction {
            kind,
            actor: item.controller,
            controller: item.controller,
            victim: Some(victim),
            source: item.source.or_rollback("object-backed packet").object,
            required: usize::from(!kind.optional()),
            selected: Default::default(),
            candidates: candidates.into(),
        });
        true
    }
    pub(super) fn reveal_random_hand_card(&mut self, player: Player) -> Option<CardId> {
        let mut selected = Vec::new();
        self.select_random_hand_cards(player, 1, &mut selected);
        let card = selected.pop()?;
        // A repeat reveal still has a public result even when hand knowledge is unchanged.
        self.record_zone_reveal(self.state.objects[card as usize].card, player, Zone::Hand);
        self.remember_public_hand(self.object_ref(card));
        Some(card)
    }

    fn revealed_kind_color_matches(&self, id: CardId, kinds: u16, colors: u8) -> bool {
        self.current_kinds(id) & kinds != 0
            && ability_world::CharacteristicWorld::colors(self, id) & colors != 0
    }

    pub(super) fn start_revealed_hand_kind_choice(
        &mut self,
        item: &SpellView,
        kind: HandChoiceKind,
    ) -> bool {
        let victim = if matches!(
            kind,
            HandChoiceKind::ExileRevealedKindsUntilSourceLeaves { .. }
        ) {
            item.controller.other()
        } else if let Some(player) = self.program_players(PlayerSet::Targeted, item).next() {
            player
        } else {
            return false;
        };
        let (included, excluded) = match kind {
            HandChoiceKind::ExileRevealedKindsUntilSourceLeaves { kinds }
            | HandChoiceKind::DiscardRevealedKinds { kinds }
            | HandChoiceKind::MayDiscardRevealedKinds { kinds }
            | HandChoiceKind::ExileRevealedKinds { kinds }
            | HandChoiceKind::ExileHandThenGraveyard { kinds, .. } => (Some(kinds), 0),
            HandChoiceKind::ExileRevealedExceptKindsUntilSourceLeaves { excluded } => {
                (None, excluded)
            }
            HandChoiceKind::DiscardRevealedNonlegendaryNonland => (None, 2),
            HandChoiceKind::ExileRevealedManaValueAtLeast(_)
            | HandChoiceKind::ExileRevealedKindsOfColors { .. } => (None, 0),
            _ => unreachable!("revealed hand kind choice"),
        };
        let hand = self.exact_hand(victim);
        // Revealing is mandatory even if there is no eligible card or the source already left.
        self.reveal_hand_refs(&hand);
        if matches!(
            kind,
            HandChoiceKind::DiscardRevealedKinds { .. }
                | HandChoiceKind::MayDiscardRevealedKinds { .. }
                | HandChoiceKind::DiscardRevealedNonlegendaryNonland
        ) && self.resolution_discard_or_sacrifice_prohibited(victim)
        {
            return false;
        }
        let source = item
            .source
            .or_rollback("object-backed revealed hand choice")
            .object;
        if matches!(
            kind,
            HandChoiceKind::ExileRevealedKindsUntilSourceLeaves { .. }
                | HandChoiceKind::ExileRevealedExceptKindsUntilSourceLeaves { .. }
        ) && !self.has_not_left_battlefield(source)
        {
            return false;
        }
        let candidates: Vec<_> = hand
            .into_iter()
            .filter(|r| {
                if let HandChoiceKind::ExileRevealedManaValueAtLeast(minimum) = kind {
                    return self.object_mana_value(r.card) >= minimum;
                }
                if let HandChoiceKind::ExileRevealedKindsOfColors { kinds, colors } = kind {
                    return self.revealed_kind_color_matches(r.card, kinds, colors);
                }
                let kinds = self.current_kinds(r.card);
                kinds & excluded == 0
                    && included.is_none_or(|required| kinds & required != 0)
                    && (kind != HandChoiceKind::DiscardRevealedNonlegendaryNonland
                        || !ability_world::CharacteristicWorld::legendary(self, r.card))
            })
            .collect();
        let mut interaction = HandInteraction {
            kind,
            actor: item.controller,
            controller: item.controller,
            victim: Some(victim),
            source,
            required: usize::from(!kind.optional()),
            selected: Default::default(),
            candidates: candidates.into(),
        };
        if interaction.candidates.is_empty()
            && !self.advance_hand_graveyard_choice(&mut interaction)
        {
            return false;
        }
        self.set_hand_interaction(interaction);
        true
    }
    fn advance_hand_graveyard_choice(&self, interaction: &mut HandInteraction) -> bool {
        let HandChoiceKind::ExileHandThenGraveyard {
            kinds,
            zone: Zone::Hand,
        } = interaction.kind
        else {
            return false;
        };
        interaction.kind = HandChoiceKind::ExileHandThenGraveyard {
            kinds,
            zone: Zone::Graveyard,
        };
        interaction.candidates = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|&(id, object)| {
                object.zone == Zone::Graveyard
                    && Some(object.owner) == interaction.victim
                    && object.is_card()
                    && self.current_kinds(id as CardId) & kinds != 0
            })
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        !interaction.candidates.is_empty()
    }
    pub(super) fn start_private_hand_exile_nonland_with_play_surcharge(
        &mut self,
        item: &SpellView,
        surcharge: std::num::NonZeroU32,
    ) -> bool {
        self.start_private_hand_exile_nonland(
            item,
            HandChoiceKind::LookMayExileNonlandWithPlaySurcharge(surcharge),
        )
    }
    pub(super) fn start_private_hand_exile_nonland(
        &mut self,
        item: &SpellView,
        kind: HandChoiceKind,
    ) -> bool {
        let Some(victim) = self.program_players(PlayerSet::Targeted, item).next() else {
            return false;
        };
        let hand = self.exact_hand(victim);
        if hand.is_empty() {
            return false;
        }
        self.set_hand_interaction(HandInteraction {
            kind,
            actor: item.controller,
            controller: item.controller,
            victim: Some(victim),
            source: item
                .source
                .or_rollback("object-backed private hand choice")
                .object,
            required: 0,
            selected: Default::default(),
            candidates: hand.into(),
        });
        true
    }
    pub(super) fn start_revealed_hand_nonland_choice(
        &mut self,
        item: &SpellView,
        victim: Player,
        kind: HandChoiceKind,
    ) -> bool {
        let hand = self.exact_hand(victim);
        // A hand containing only lands must still be revealed in its entirety.
        self.reveal_hand_refs(&hand);
        if kind == HandChoiceKind::MayDiscardRevealedNonland
            && self.resolution_discard_or_sacrifice_prohibited(victim)
        {
            return false;
        }
        let mut candidates: Vec<_> = hand
            .into_iter()
            .filter(|r| self.current_kinds(r.card) & 2 == 0)
            .collect();
        if matches!(
            kind,
            HandChoiceKind::ExileNonlandFromHandOrGraveyard
                | HandChoiceKind::ExileRevealedNonlandOrAnyGraveyardCard
        ) {
            candidates.extend(self.state.objects.iter().enumerate().filter_map(|(i, o)| {
                let card = i as CardId;
                (o.owner == victim
                    && o.zone == Zone::Graveyard
                    && o.is_card()
                    && (kind == HandChoiceKind::ExileRevealedNonlandOrAnyGraveyardCard
                        || self.current_kinds(card) & 2 == 0))
                    .then(|| self.object_ref(card))
            }));
        }
        if candidates.is_empty() {
            return false;
        }
        self.set_hand_interaction(HandInteraction {
            kind,
            actor: item.controller,
            controller: item.controller,
            victim: Some(victim),
            source: item
                .source
                .or_rollback("object-backed revealed hand choice")
                .object,
            required: usize::from(!kind.optional()),
            selected: Default::default(),
            candidates: candidates.into(),
        });
        true
    }
    /// Candidates and selections are independent ordered cohorts. Preserve
    /// order while excluding previously chosen incarnations in one pass.
    fn hand_candidates<'a>(
        &'a self,
        interaction: &'a HandInteraction,
        proposed: Option<&'a Action>,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        let selected = linear::IdSet::objects(&interaction.selected);
        interaction
            .candidates
            .iter()
            .copied()
            .filter(move |&reference| {
proposed.is_none_or(|a| matches!(a,Action::ChooseHandCard {object:Some(wanted)} if *wanted==reference)) &&                 !selected.contains(linear::identity(Some(reference)))
                    && self.hand_choice_matches(interaction, reference)
            })
    }
    fn hand_choice_matches(&self, interaction: &HandInteraction, reference: ObjectRef) -> bool {
        if self.object_ref(reference.card) != reference {
            return false;
        }
        let o = &self.state.objects[reference.card as usize];
        let in_hand = o.zone == Zone::Hand && Some(o.owner) == interaction.victim && o.is_card();
        match interaction.kind {
            HandChoiceKind::LookOnly => false,
            HandChoiceKind::LookMayExileUntilSourceLeaves => {
                in_hand
                    && !o.card.is_land()
                    && self.on_battlefield(interaction.source.card)
                    && self.object_ref(interaction.source.card) == interaction.source
            }
            HandChoiceKind::RevealOptional { subtype }
            | HandChoiceKind::RevealSubtypeReflexive { subtype, .. } => {
                in_hand && self.has_subtype(reference.card, subtype)
            }
            HandChoiceKind::DeployCreatures
            | HandChoiceKind::DeployLands
            | HandChoiceKind::DeployPermanents
            | HandChoiceKind::DeployFaceDownArtifacts => unreachable!(),
            HandChoiceKind::LookDiscardNonland
            | HandChoiceKind::LookMayExileNonlandWithPlaySurcharge(_)
            | HandChoiceKind::LookMayExileNonlandThenVictimDraw => {
                in_hand && self.current_kinds(reference.card) & 2 == 0
            }
            HandChoiceKind::ChooseForManaValueGuess { .. }
            | HandChoiceKind::LookDiscardDraw
            | HandChoiceKind::LookDiscard
            | HandChoiceKind::DiscardNonlandReflexive { .. }
            | HandChoiceKind::DiscardAnyReflexive { .. }
            | HandChoiceKind::RevealSubset
            | HandChoiceKind::RevealSubsetForControlledCast
            | HandChoiceKind::ExileRevealedForControlledCast
            | HandChoiceKind::DiscardRevealed => in_hand,
            HandChoiceKind::DiscardRevealedManaValuePartition {
                maximum,
                choosing_high,
            } => {
                in_hand
                    && self.revealed_mana_value_discard_group(reference, maximum)
                        == Some(choosing_high)
            }
            HandChoiceKind::DiscardRevealedKinds { kinds }
            | HandChoiceKind::MayDiscardRevealedKinds { kinds }
            | HandChoiceKind::ExileRevealedKindsUntilSourceLeaves { kinds }
            | HandChoiceKind::ExileOwnWithCountdown { kinds, .. }
            | HandChoiceKind::ExileRevealedKinds { kinds } => {
                o.zone == Zone::Hand
                    && Some(o.owner) == interaction.victim
                    && o.is_card()
                    && self.current_kinds(reference.card) & kinds != 0
            }
            HandChoiceKind::DiscardRevealedNonlegendaryNonland => {
                in_hand
                    && self.current_kinds(reference.card) & 2 == 0
                    && !ability_world::CharacteristicWorld::legendary(self, reference.card)
            }
            HandChoiceKind::ExileRevealedManaValueAtLeast(minimum) => {
                in_hand && self.object_mana_value(reference.card) >= minimum
            }
            HandChoiceKind::ExileRevealedKindsOfColors { kinds, colors } => {
                in_hand && self.revealed_kind_color_matches(reference.card, kinds, colors)
            }
            HandChoiceKind::ExileRevealedExceptKindsUntilSourceLeaves { excluded } => {
                in_hand && self.current_kinds(reference.card) & excluded == 0
            }
            HandChoiceKind::ExileRevealedNonland
            | HandChoiceKind::ExileRevealedNonlandRemember
            | HandChoiceKind::MayExileNonlandThenExileOwnUnlessColor(_)
            | HandChoiceKind::MayDiscardRevealedNonland
            | HandChoiceKind::ExileRevealedNonlandCast
            | HandChoiceKind::ExileRevealedNonlandReward { .. } => {
                o.zone == Zone::Hand
                    && Some(o.owner) == interaction.victim
                    && o.is_card()
                    && self.current_kinds(reference.card) & 2 == 0
            }
            HandChoiceKind::ExileNonlandFromHandOrGraveyard
            | HandChoiceKind::ExileRevealedNonlandOrAnyGraveyardCard => {
                matches!(o.zone, Zone::Hand | Zone::Graveyard)
                    && Some(o.owner) == interaction.victim
                    && o.is_card()
                    && ((o.zone == Zone::Graveyard
                        && interaction.kind
                            == HandChoiceKind::ExileRevealedNonlandOrAnyGraveyardCard)
                        || self.current_kinds(reference.card) & 2 == 0)
            }
            HandChoiceKind::ExileHandThenGraveyard { kinds, zone } => {
                o.zone == zone
                    && Some(o.owner) == interaction.victim
                    && o.is_card()
                    && self.current_kinds(reference.card) & kinds != 0
            }
            HandChoiceKind::DiscardRevealedNonlandOrMoveExile => {
                in_hand
                    && !o.card.is_land()
                    && !discard_events::discard_or_sacrifice_prohibited(
                        self,
                        o.owner,
                        Some(interaction.controller),
                    )
            }
            HandChoiceKind::ExileRevealedLinked
            | HandChoiceKind::ExileRevealedLinkedForReturn
            | HandChoiceKind::ExileRevealedLinkedOptional => {
                o.zone == Zone::Hand
                    && Some(o.owner) == interaction.victim
                    && !o.is_token()
                    && !o.card.is_land()
            }
            HandChoiceKind::ExileRevealedOrCreature => {
                self.on_battlefield(interaction.source.card)
                    && self.object_ref(interaction.source.card) == interaction.source
                    && (o.zone == Zone::Battlefield
                        || (o.zone == Zone::Hand
                            && o.is_card()
                            && Some(o.owner) == interaction.victim
                            && !o.card.is_land()))
            }
            HandChoiceKind::Behold => {
                (o.zone == Zone::Battlefield && o.controller == interaction.controller)
                    || (o.zone == Zone::Hand && o.owner == interaction.controller && o.is_card())
            }
            HandChoiceKind::BeholdOptional { subtype } => {
                (o.zone == Zone::Battlefield
                    && o.controller == interaction.controller
                    && self.has_subtype(reference.card, subtype))
                    || (o.zone == Zone::Hand
                        && o.owner == interaction.controller
                        && o.is_card()
                        && self.has_subtype(reference.card, subtype))
            }
        }
    }
    pub(super) fn visit_hand_card_choices(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if self.hand_deployment_active() {
            return self.visit_hand_deployment(proposed, emit);
        }
        let interaction = match match self.state.linked_choices.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .hand
        .as_ref()
        {
            Some(value) => value,
            None => return false,
        };
        if let Some(
            action @ Action::ChooseHandCard {
                object: Some(object),
            },
        ) = proposed
            && matches!(
                interaction.kind,
                HandChoiceKind::DiscardRevealedManaValuePartition { .. }
            )
        {
            // The reveal captured the full hand in physical card order, and
            // at most one earlier selection can still belong to the hand.
            return interaction
                .candidates
                .search_ordered_key(&object.card, |candidate| candidate.card)
                .is_ok_and(|index| interaction.candidates[index] == *object)
                && !interaction.selected.contains(object)
                && self.hand_choice_matches(interaction, *object)
                && emit(action.clone());
        }
        if interaction.kind.optional() && emit(Action::ChooseHandCard { object: None }) {
            return true;
        }
        self.hand_candidates(interaction, proposed).any(|object| {
            emit(Action::ChooseHandCard {
                object: Some(object),
            })
        })
    }
    pub(super) fn choose_hand_card(&mut self, object: Option<ObjectRef>) {
        if self.hand_deployment_active() {
            self.choose_hand_deployment(object);
            return;
        }
        let mut interaction = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .hand
            .take()
            .or_rollback("hand");
        if let HandChoiceKind::RevealSubtypeReflexive { ability, .. } = interaction.kind {
            if let Some(object) = object {
                interaction.selected.push(object);
                self.set_hand_interaction(*interaction);
                return;
            }
            let mut revealed = std::mem::take(&mut interaction.selected);
            let allowed = linear::IdSet::objects(&interaction.candidates);
            revealed.retain(|&object| {
                allowed.contains(linear::identity(Some(object)))
                    && self.hand_choice_matches(&interaction, object)
            });
            self.reveal_hand_refs(&revealed);
            let item = self.state.active_resolution().item.clone();
            self.queue_reflexive_objects(&item, ability, revealed);
            self.run_program();
            return;
        }
        if let HandChoiceKind::DiscardAnyReflexive { ability } = interaction.kind {
            if let Some(object) = object {
                interaction.selected.push(object);
                self.set_hand_interaction(*interaction);
                return;
            }
            let cards = interaction
                .selected
                .iter()
                .filter_map(|&reference| {
                    let card = &self.state.objects[reference.card as usize];
                    (self.object_ref(reference.card) == reference
                        && card.zone == Zone::Hand
                        && card.owner == interaction.controller
                        && card.is_card())
                    .then_some(reference.card)
                })
                .collect::<Vec<_>>();
            self.discard_batch_with_after(
                &cards,
                None,
                Some(interaction.controller),
                Some(discard_events::DiscardAfter::ReflexiveCount {
                    controller: interaction.controller,
                    ability,
                    nonland_only: false,
                }),
            );
            self.run_program();
            return;
        }
        if matches!(
            interaction.kind,
            HandChoiceKind::RevealSubset | HandChoiceKind::RevealSubsetForControlledCast
        ) {
            interaction.selected.push(object.or_rollback("object"));
            if interaction.selected.len() == interaction.required {
                self.reveal_hand_refs(&interaction.selected);
                if interaction.kind == HandChoiceKind::RevealSubset
                    && interaction.victim.is_some_and(|victim| {
                        self.resolution_discard_or_sacrifice_prohibited(victim)
                    })
                {
                    self.run_program();
                    return;
                }
                interaction.candidates = std::mem::take(&mut interaction.selected);
                interaction.kind =
                    if interaction.kind == HandChoiceKind::RevealSubsetForControlledCast {
                        HandChoiceKind::ExileRevealedForControlledCast
                    } else {
                        HandChoiceKind::DiscardRevealed
                    };
                interaction.actor = interaction.controller;
                interaction.required = 1;
            }
            self.set_hand_interaction(*interaction);
            return;
        }
        if let Some(object) = object {
            match interaction.kind {
                HandChoiceKind::ExileHandThenGraveyard { .. } => {
                    interaction.selected.push(object);
                    if self.advance_hand_graveyard_choice(&mut interaction) {
                        self.set_hand_interaction(*interaction);
                        return;
                    }
                    let cards = interaction
                        .selected
                        .iter()
                        .filter(|r| self.object_ref(r.card) == **r)
                        .map(|r| r.card)
                        .collect::<Vec<_>>();
                    let events = self.move_objects_raw(&cards, Zone::Exile);
                    self.finish_zone_events(&events, &[]);
                }
                HandChoiceKind::ChooseForManaValueGuess {
                    player,
                    greater_than,
                } => {
                    self.state.pending = Pending::GuessManaValue {
                        player,
                        chosen: object,
                        greater_than,
                    };
                    return;
                }
                HandChoiceKind::LookOnly => unreachable!("look-only has no card action"),
                HandChoiceKind::ExileRevealedForControlledCast => {
                    let event = self.move_object(object.card, Zone::Exile);
                    if event.moved && event.destination == Zone::Exile {
                        self.grant_source_bound_exile_cast(
                            interaction.source,
                            interaction.controller,
                            event.after,
                        );
                    }
                }
                HandChoiceKind::DiscardNonlandReflexive { ability } => {
                    self.discard_batch_with_after(
                        &[object.card],
                        None,
                        Some(interaction.controller),
                        Some(discard_events::DiscardAfter::ReflexiveCount {
                            controller: interaction.controller,
                            ability,
                            nonland_only: true,
                        }),
                    );
                }
                HandChoiceKind::LookDiscardDraw => {
                    self.discard_batch_with_after(
                        &[object.card],
                        None,
                        Some(interaction.controller),
                        Some(discard_events::DiscardAfter::DrawFixed(
                            interaction.victim.or_rollback("victim"),
                            1,
                        )),
                    );
                }
                HandChoiceKind::DiscardRevealedManaValuePartition { maximum, .. } => {
                    interaction.selected.push(object);
                    if interaction.selected.len() < interaction.required {
                        interaction.kind = HandChoiceKind::DiscardRevealedManaValuePartition {
                            maximum,
                            choosing_high: true,
                        };
                        self.set_hand_interaction(*interaction);
                        return;
                    }
                    let cards = interaction
                        .selected
                        .iter()
                        .map(|object| object.card)
                        .collect::<Vec<_>>();
                    self.discard_batch_caused(&cards, None, Some(interaction.controller));
                }
                HandChoiceKind::DiscardRevealed if interaction.required > 1 => {
                    interaction.selected.push(object);
                    if interaction.selected.len() < interaction.required {
                        self.set_hand_interaction(*interaction);
                        return;
                    }
                    let cards = interaction
                        .selected
                        .iter()
                        .map(|r| r.card)
                        .collect::<Vec<_>>();
                    self.discard_batch_caused(&cards, None, Some(interaction.controller))
                }
                HandChoiceKind::LookDiscardNonland
                | HandChoiceKind::LookDiscard
                | HandChoiceKind::DiscardRevealed
                | HandChoiceKind::DiscardRevealedKinds { .. }
                | HandChoiceKind::DiscardRevealedNonlegendaryNonland
                | HandChoiceKind::DiscardRevealedNonlandOrMoveExile => {
                    self.discard_batch_caused(&[object.card], None, Some(interaction.controller))
                }
                HandChoiceKind::MayDiscardRevealedKinds { .. }
                | HandChoiceKind::MayDiscardRevealedNonland => {
                    let resolution = self.state.active_resolution_mut();
                    let skip_if_chosen = match resolution.program[resolution.pc - 1] {
                        Instruction::RevealTargetHandMayDiscard { skip_if_chosen, .. }
                        | Instruction::RevealTargetHandMayDiscardNonland { skip_if_chosen } => {
                            skip_if_chosen
                        }
                        _ => unreachable!("optional revealed discard continuation"),
                    };
                    resolution.pc += skip_if_chosen;
                    self.discard_batch_caused(&[object.card], None, Some(interaction.controller));
                }
                HandChoiceKind::ExileRevealedKinds { .. }
                | HandChoiceKind::ExileRevealedKindsOfColors { .. }
                | HandChoiceKind::ExileRevealedManaValueAtLeast(_)
                | HandChoiceKind::ExileRevealedNonlandOrAnyGraveyardCard
                | HandChoiceKind::ExileRevealedNonland => {
                    self.move_object(object.card, Zone::Exile);
                }
                HandChoiceKind::ExileOwnWithCountdown {
                    counter,
                    amount,
                    generic_reduction,
                    ..
                } => {
                    let event = self.move_object(object.card, Zone::Exile);
                    if event.moved && event.destination == Zone::Exile {
                        self.grant_exile_countdown(event.after, counter, amount, generic_reduction);
                    }
                }
                HandChoiceKind::ExileNonlandFromHandOrGraveyard
                | HandChoiceKind::ExileRevealedNonlandRemember => {
                    let event = self.move_object(object.card, Zone::Exile);
                    if event.moved && event.destination == Zone::Exile {
                        self.state
                            .active_resolution_mut()
                            .milled
                            .extend(event.objects_after());
                    }
                }
                HandChoiceKind::MayExileNonlandThenExileOwnUnlessColor(color) => {
                    let event = self.move_object(object.card, Zone::Exile);
                    if event.moved
                        && event.destination == Zone::Exile
                        && ability_world::CharacteristicWorld::colors(self, event.after.card)
                            & (1 << color.index())
                            == 0
                    {
                        let item = self.state.active_resolution().item.clone();
                        if self.start_player_exiles_hand_card(&item, interaction.controller) {
                            return;
                        }
                    }
                }
                HandChoiceKind::LookMayExileNonlandWithPlaySurcharge(surcharge) => {
                    let event = self.move_object(object.card, Zone::Exile);
                    if event.moved && event.destination == Zone::Exile {
                        self.grant_taxed_exile_play(event.before.owner, event.after, surcharge);
                    }
                }
                HandChoiceKind::LookMayExileNonlandThenVictimDraw => {
                    let event = self.move_object(object.card, Zone::Exile);
                    if event.moved && event.destination == Zone::Exile {
                        self.draw_many(event.before.owner, 1);
                    }
                }
                HandChoiceKind::ExileRevealedNonlandReward { maximum, token } => {
                    let mana_value = self.object_mana_value(object.card);
                    self.move_object(object.card, Zone::Exile);
                    if mana_value <= maximum {
                        self.create_tokens(interaction.controller, token, 1, false);
                    }
                }
                HandChoiceKind::ExileRevealedNonlandCast => {
                    let event = self.move_object(object.card, Zone::Exile);
                    if event.moved
                        && event.destination == Zone::Exile
                        && let Some(permission) = self.grant_exile_play_permission_with_expiry(
                            interaction.controller,
                            event.after,
                            None,
                            exile::ExilePlayExpiry::WhileExiled,
                        )
                    {
                        permission.cast_only = true;
                        permission.spend_any_mana = true;
                    }
                }
                HandChoiceKind::ExileRevealedKindsUntilSourceLeaves { .. }
                | HandChoiceKind::ExileRevealedExceptKindsUntilSourceLeaves { .. } => {
                    let item = self.state.active_resolution().item.clone();
                    let events = self.exile_objects_until_source_leaves_origin(
                        interaction.source,
                        &[object],
                        item.source_ability_origin,
                    );
                    self.remember_linked_exile_events(&item, &events);
                }
                HandChoiceKind::ExileRevealedOrCreature
                | HandChoiceKind::LookMayExileUntilSourceLeaves => {
                    let origin = self
                        .state
                        .resolving
                        .as_ref()
                        .and_then(|r| r.item.source_ability_origin);
                    self.exile_objects_until_source_leaves_origin(
                        interaction.source,
                        &[object],
                        origin,
                    );
                }
                HandChoiceKind::ExileRevealedLinked => {
                    let event = self.move_object(object.card, Zone::Exile);
                    if event.moved && event.destination == Zone::Exile {
                        let ability_origin = self
                            .state
                            .resolving
                            .as_ref()
                            .or_rollback("active resolution")
                            .item
                            .source_ability_origin;
                        self.state
                            .linked_choices
                            .get_or_insert_default()
                            .null_cast_links
                            .push(linked_choices::NullCastLink {
                                exiled_turn: self.state.turn,
                                source: interaction.source,
                                exiled: event.after,
                                ability_origin,
                            });
                    }
                }
                HandChoiceKind::ExileRevealedLinkedForReturn
                | HandChoiceKind::ExileRevealedLinkedOptional => {
                    let event = self.move_object(object.card, Zone::Exile);
                    if event.moved && event.destination == Zone::Exile {
                        let item = &self.state.active_resolution().item;
                        let ability_origin = item.source_ability_origin;
                        let acquired_link_cohort = item.linked_activation_cohort();
                        self.state
                            .linked_choices
                            .get_or_insert_default()
                            .links
                            .push(LinkedExileView {
                                exiled_turn: self.state.turn,
                                source: interaction.source,
                                exiled: event.after,
                                ability_origin,
                                acquired_link_cohort,
                            });
                    }
                }
                HandChoiceKind::Behold => {
                    if self.state.objects[object.card as usize].zone == Zone::Hand {
                        self.reveal_hand_refs(&[object]);
                    }
                    if let Some(land) = self
                        .state
                        .resolving
                        .as_ref()
                        .or_rollback("active resolution")
                        .search_result
                        .as_ref()
                        .and_then(|r| r.entered)
                        && self.object_ref(land.card) == land
                        && self.on_battlefield(land.card)
                    {
                        self.untap_objects(&[land.card], untap_rules::UntapCause::Effect);
                    }
                }
                HandChoiceKind::RevealOptional { .. } => self.reveal_hand_refs(&[object]),
                HandChoiceKind::BeholdOptional { .. } => {
                    if self.state.objects[object.card as usize].zone == Zone::Hand {
                        self.reveal_hand_refs(&[object]);
                    }
                }
                HandChoiceKind::RevealSubset
                | HandChoiceKind::RevealSubsetForControlledCast
                | HandChoiceKind::RevealSubtypeReflexive { .. }
                | HandChoiceKind::DiscardAnyReflexive { .. }
                | HandChoiceKind::DeployCreatures
                | HandChoiceKind::DeployLands
                | HandChoiceKind::DeployPermanents
                | HandChoiceKind::DeployFaceDownArtifacts => unreachable!(),
            }
        }
        if object.is_none() && interaction.kind == HandChoiceKind::DiscardRevealedNonlandOrMoveExile
        {
            let item = self.state.active_resolution().item.clone();
            if self.start_effect_choice(
                &item,
                EffectChoiceKind::MoveFaceUpExileToGraveyard {
                    owner: interaction.victim.or_rollback("victim"),
                },
                PlayerSet::Controller,
                SacrificeFilter::ANY,
                1,
                Some(0),
            ) {
                return;
            }
        }
        if interaction.kind == HandChoiceKind::Behold {
            self.state.active_resolution_mut().search_result = None;
        }
        if object.is_none()
            && matches!(
                interaction.kind,
                HandChoiceKind::BeholdOptional { .. } | HandChoiceKind::RevealOptional { .. }
            )
        {
            let resolution = self.state.active_resolution_mut();
            let skip = match resolution.program[resolution.pc - 1] {
                Instruction::MayBehold { skip, .. }
                | Instruction::MayRevealHandSubtype { skip, .. } => skip,
                _ => unreachable!("optional reveal continuation"),
            };
            resolution.pc += skip;
        }
        self.run_program();
    }
    pub(super) fn hand_choice_visible(&self, viewer: Player) -> bool {
        let Pending::HandCardChoice { player } = self.state.pending else {
            return false;
        };
        self.shares_information(viewer, player)
            || !self.hand_deployment_active()
                && self
                    .state
                    .linked_choices
                    .as_ref()
                    .and_then(|c| c.hand.as_ref())
                    .is_some_and(|interaction| {
                        matches!(
                            interaction.kind,
                            HandChoiceKind::ExileHandThenGraveyard { .. }
                                | HandChoiceKind::ExileNonlandFromHandOrGraveyard
                                | HandChoiceKind::ExileRevealedNonlandOrAnyGraveyardCard
                        )
                    })
    }
    pub(super) fn hand_choice_view(
        &self,
        viewer: Player,
        rows: &[Action],
    ) -> Option<HandChoiceView> {
        if !self.hand_choice_visible(viewer) {
            return None;
        }
        if self.hand_deployment_active() {
            return self.hand_deployment_view(viewer, rows);
        }
        let interaction = self.state.linked_choices.as_ref()?.hand.as_ref()?;
        Some(HandChoiceView {
            kind: interaction.kind,
            actor: interaction.actor,
            victim: interaction.victim,
            required: interaction.required,
            selected: interaction.selected.to_vec(),
            candidates: Self::listed_objects(rows),
            inspected_cards: matches!(
                interaction.kind,
                HandChoiceKind::LookOnly
                    | HandChoiceKind::LookDiscardDraw
                    | HandChoiceKind::LookDiscardNonland
                    | HandChoiceKind::LookDiscard
                    | HandChoiceKind::LookMayExileUntilSourceLeaves
                    | HandChoiceKind::LookMayExileNonlandWithPlaySurcharge(_)
                    | HandChoiceKind::LookMayExileNonlandThenVictimDraw
            )
            .then(|| {
                interaction
                    .candidates
                    .iter()
                    .filter(|&&reference| {
                        self.object_ref(reference.card) == reference
                            && self.state.objects[reference.card as usize].zone == Zone::Hand
                    })
                    .map(|reference| self.object_view(reference.card))
                    .collect()
            }),
            optional: interaction.kind.optional(),
        })
    }
}
