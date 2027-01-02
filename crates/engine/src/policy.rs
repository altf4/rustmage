//! Smoke policies for tests and benchmarks; not a training implementation.
use crate::cards::{CounterKind, Effect, Instruction, PlayerSet, ReturnSpec, TargetMove};
use crate::engine::{AttachmentControl, CastCostClause};
use crate::{Action, CardId, CastMethod, Game, ObjectRef, Observation, StackKind, Target, Zone};
use std::collections::{BTreeMap, BTreeSet};

/// Per-game memory for deterministic smoke play. Selecting an attacker
/// can be legal even when the final declaration cannot be paid for.
#[derive(Clone, Debug, Default)]
pub struct AttackAttempts {
    last: Option<Attack>,
    required: bool,
    selected: BTreeSet<Attack>,
    cancelled: BTreeMap<BTreeSet<Attack>, BTreeSet<Attack>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Attack {
    Player(CardId),
    Planeswalker(CardId, ObjectRef),
    Battle(CardId, ObjectRef),
}

fn attack(action: &Action) -> Option<Attack> {
    match *action {
        Action::Attack { card } => Some(Attack::Player(card)),
        Action::AttackPlaneswalker { card, defender } => Some(Attack::Planeswalker(card, defender)),
        Action::AttackBattle { card, defender } => Some(Attack::Battle(card, defender)),
        _ => None,
    }
}

impl AttackAttempts {
    /// Different defenders can have different costs for the same creature.
    pub fn allows(&self, action: &Action) -> bool {
        attack(action).is_none_or(|pair| {
            self.cancelled
                .get(&self.selected)
                .is_none_or(|rejected| !rejected.contains(&pair))
        })
    }

    /// Record the chosen action and the menu that offered it. Returns true
    /// when a cancellation rules out a new continuation for this combat.
    pub fn record(&mut self, action: &Action, menu: &[Action]) -> bool {
        match action {
            Action::CancelAttackDeclaration => {
                let Some(last) = self.last.take() else {
                    return false;
                };
                let mut previous = std::mem::take(&mut self.selected);
                previous.remove(&last);
                return self.cancelled.entry(previous).or_default().insert(last);
            }
            Action::FinishAttackers => *self = Self::default(),
            _ => {
                if let Some(pair) = attack(action) {
                    if self.last.is_none() {
                        self.required = !menu.contains(&Action::FinishAttackers);
                    }
                    // If passing is legal, simply drop each failed attack.
                    // A mandatory attack can be legal in another group. Keep
                    // the group as a set so its order does not matter.
                    if self.required {
                        self.selected.insert(pair);
                    }
                    self.last = Some(pair);
                }
            }
        }
        false
    }

    /// Select an original menu index, ignoring cancelled attack proposals.
    /// Call `record` with the action actually chosen, including overrides.
    pub fn smoke_index(&self, game: &Game, actions: &[Action]) -> usize {
        let Some(actor) = game.actor() else {
            return actions.len();
        };
        let Ok(observation) = game.try_observe(actor) else {
            return actions.len();
        };
        self.smoke_index_from_observation(&observation, actions)
    }

    /// Reuse an existing player view and retain failed declarations.
    pub fn smoke_index_from_observation(
        &self,
        observation: &Observation,
        actions: &[Action],
    ) -> usize {
        choose(observation, actions, self)
    }
}

/// Deterministic simple policy: keep, play lands, cast, attack, block, tap, pass.
/// Uses only the acting player's observation and the offered action list.
/// Returns `actions.len()` if there is no actor or no action to choose.
pub fn smoke_index(game: &Game, actions: &[Action]) -> usize {
    AttackAttempts::default().smoke_index(game, actions)
}

/// Score offered actions from the actor's observation, without observing twice.
/// Returns `actions.len()` if there is no actor or no action to choose.
pub fn smoke_index_from_observation(observation: &Observation, actions: &[Action]) -> usize {
    AttackAttempts::default().smoke_index_from_observation(observation, actions)
}

// Match the use record of the specific activation. A creature inheriting
// an ability does not share the donor's printed activation bit.
fn used_activation(observation: &Observation, action: &Action) -> Option<&'static [Instruction]> {
    let (definition, index) = match *action {
        Action::Activate { card, ability, .. }
        | Action::BeginActivate { card, ability, .. }
        | Action::AnnounceActivate { card, ability, .. } => {
            let object = observation.objects.iter().find(|o| o.id == card)?;
            let bit = 1u64.checked_shl(u32::from(ability))?;
            (object.used_abilities & bit != 0).then_some((object.card, ability))?
        }
        Action::AnnounceInheritedAbility { source, slot, .. } => {
            let row = observation
                .inherited_abilities
                .iter()
                .find(|r| r.source == source && r.slot == slot && r.used)?;
            (row.definition, row.ability)
        }
        _ => return None,
    };
    Some(definition.activations().get(usize::from(index))?.program)
}

fn choose(observation: &Observation, actions: &[Action], attempts: &AttackAttempts) -> usize {
    let Some(actor) = observation.actor else {
        return actions.len();
    };
    // Keep enough life to survive known additional costs, such as the
    // payment for casting a spell from the graveyard.
    let x_life_budget = observation
        .announcing
        .as_ref()
        .filter(|spell| spell.pays_x_life())
        .map(|_| {
            let fees: i128 = observation
                .cast_costs
                .iter()
                .flat_map(|costs| &costs.clauses)
                .filter(|row| !row.paid)
                .map(|row| match row.clause {
                    CastCostClause::Life(n) | CastCostClause::AlternativeLife(n) => i128::from(n),
                    _ => 0,
                })
                .sum();
            observation.players[actor.index()].life.saturating_sub(fees)
        });
    // Fundable declarations are offered before any speculative mana activation.
    // Preserve spare sources for later steps once those declarations are exhausted.
    let tap_for_payment = observation.announcing.is_some()
        || observation.plot_payment.is_some()
        || observation.room_unlock_payment.is_some()
        || observation.payment_request.is_some()
        || observation.attack_payment.is_some()
        || observation.block_payment.is_some();
    let resolution_mana_score =
        |request: &crate::ResolutionPaymentView, payment: crate::Mana, production: crate::Mana| {
            let pool = observation.players[request.payer.index()].mana;
            let deficit = |pool: crate::Mana| {
                std::iter::once(request.cost)
                    .chain(request.alternatives.iter().copied())
                    .map(|cost| {
                        let colored: u64 = pool
                            .iter()
                            .zip(cost.colored)
                            .map(|(&pool, need)| u64::from(need.saturating_sub(pool)))
                            .sum();
                        let spare: u64 = pool
                            .iter()
                            .zip(cost.colored)
                            .map(|(&pool, need)| u64::from(pool.saturating_sub(need)))
                            .sum();
                        colored + u64::from(cost.generic).saturating_sub(spare)
                    })
                    .fold(u64::MAX, u64::min)
            };
            let mut after = pool;
            for (i, amount) in after.iter_mut().enumerate() {
                let Some(next) = amount
                    .checked_sub(payment[i])
                    .and_then(|n| n.checked_add(production[i]))
                else {
                    return -2;
                };
                *amount = next;
            }
            if deficit(after) < deficit(pool) {
                70
            } else {
                -2
            }
        };
    let target_score = |program: &[Instruction], target: Target, selected: u16| -> i128 {
        // The same card can help one group and harm the next.
        let mut group = 0;
        let beneficial = program
            .iter()
            .find_map(|instruction| match instruction {
                Instruction::SelectGroup(next) => {
                    group = *next;
                    None
                }
                _ if group != selected => None,
                Instruction::PutCounters { kind, .. }
                | Instruction::DistributeCounters { kind, .. }
                | Instruction::DoubleCounterKind { kind, .. } => {
                    Some(*kind == CounterKind::PlusOne)
                }
                Instruction::DoubleCounters => Some(true),
                Instruction::GrantKeywords { keywords, .. } => {
                    Some(!keywords.contains(crate::Keywords::CANT_BLOCK))
                }
                Instruction::Connive { .. }
                | Instruction::CreateCopyToken {
                    players: crate::cards::PlayerSet::Controller,
                    ..
                }
                | Instruction::CreateCopiesOfEachTarget(_)
                | Instruction::CreateCopyTokenUntilNextEndStep { .. }
                | Instruction::CreateCounteredCopyToken { .. } => Some(true),
                Instruction::Grow {
                    power, toughness, ..
                } => Some(*power >= 0 && *toughness >= 0),
                Instruction::Untap(crate::cards::Subject::Targets)
                | Instruction::UntapAllTargets
                | Instruction::Regenerate(crate::cards::Subject::Targets)
                | Instruction::BlinkUntilEndStep { .. }
                | Instruction::BlinkExiledTargetsUntilEndStep
                | Instruction::MoveTargets {
                    movement:
                        TargetMove::Battlefield(ReturnSpec {
                            under_controller: false,
                            ..
                        }),
                    ..
                }
                | Instruction::ReturnToBattlefieldWithRole { .. }
                | Instruction::AttachSource
                | Instruction::Equip(_) => Some(true),
                Instruction::Draw(PlayerSet::Targeted, _)
                | Instruction::GainLife(PlayerSet::Targeted, _) => Some(true),
                Instruction::MoveTargets {
                    movement: TargetMove::Hand | TargetMove::HandProhibitNameUntilNextTurn,
                    ..
                } => Some(match target {
                    Target::Card(id) => observation
                        .objects
                        .iter()
                        .any(|o| o.id == id && o.zone == Zone::Graveyard),
                    _ => false,
                }),
                Instruction::MoveTargets {
                    movement:
                        TargetMove::Exile
                        | TargetMove::ExileCounting { .. }
                        | TargetMove::Destroy { .. },
                    ..
                }
                | Instruction::ExileUntilSourceLeaves(_) => Some(false),
                Instruction::Counter
                | Instruction::Damage { .. }
                | Instruction::Tap(crate::cards::Subject::Targets)
                | Instruction::LoseLife(PlayerSet::Targeted, _)
                | Instruction::Discard {
                    players: PlayerSet::Targeted,
                    ..
                }
                | Instruction::Mill(PlayerSet::Targeted, _) => Some(false),
                _ => None,
            })
            .unwrap_or(false);
        let own = match target {
            Target::Player(player) => player == actor,
            Target::Card(id) => observation
                .objects
                .iter()
                .any(|o| o.id == id && o.controller == actor),
            Target::Stack(id) => observation
                .stack
                .iter()
                .any(|item| item.id == id && item.controller == actor),
            Target::Spell(id) => observation.stack.iter().any(|item| {
                item.kind == StackKind::Spell
                    && item.source.is_some_and(|source| source.id == id)
                    && item.controller == actor
            }),
        };
        if own == beneficial { 70 } else { -10 }
    };
    let aura_score = |card: crate::Card, target: Target| {
        // A permanent returning as an Aura can lack printed Aura effects.
        // Every offered attachment is legal. Give those hosts equal weight.
        if card.aura().is_none() {
            return 0;
        }
        let bonus = card.fixed_attachment_bonus();
        let beneficial = !card.controls_attached()
            && bonus.stats.power >= 0
            && bonus.stats.toughness >= 0
            && !bonus.keywords.contains(crate::Keywords::DEFENDER)
            && !bonus.keywords.contains(crate::Keywords::CANT_BLOCK);
        let own = matches!(target, Target::Card(id) if observation.objects.iter().any(|o|o.id==id && o.controller==actor));
        if own == beneficial { 70 } else { -10 }
    };
    let retry_required_attack = attempts.required && !attempts.cancelled.is_empty();
    let score = |action: &Action| -> i128 {
        // Free equipment, removing all counters (including zero) for extra
        // turns, and repeated team boosts can use up an entire game budget.
        // Try each once per turn without changing the actual legal actions.
        if let Some(program) = used_activation(observation, action)
            && program.iter().any(|instruction| {
                matches!(
                    instruction,
                    Instruction::AttachSource
                        | Instruction::Equip(_)
                        | Instruction::ExtraTurns(_)
                        | Instruction::AffectBattlefieldGroup {
                            group: crate::cards::BattlefieldGroup::YOUR_CREATURES,
                            effect: crate::cards::BattlefieldGroupEffect::Modify { .. },
                            ..
                        }
                )
            })
        {
            return -10;
        }
        match action {
            Action::ChooseManaRollback { keep } => i128::from(*keep),
            Action::AssignLibraryPile { pile, .. } => {
                let Some(piles) = &observation.library_piles else {
                    return 0;
                };
                // A balanced split is a generic deterministic baseline, using only
                // the chooser's visible counts rather than library/RNG state.
                let [first, second] = piles.counts();
                i128::from((pile.index() == 0) == (first <= second))
            }
            Action::ChooseLibraryPile { pile } => {
                let Some(piles) = &observation.library_piles else {
                    return 0;
                };
                // Give away the smaller pile using only its public size.
                -(piles.counts()[pile.index()] as i128)
            }
            Action::AssignBattlefieldPile { pile, .. } => {
                if let Some(partition) = &observation.sacrifice_piles {
                    // The player chooses their own distribution. Prefer even sizes.
                    return -(partition.piles[actor.index()][pile.index()].len() as i128);
                }
                let Some(view) = &observation.battlefield_piles else {
                    return 0;
                };
                i128::from((pile.index() == 0) == (view.piles[0].len() <= view.piles[1].len()))
            }
            Action::ChooseBattlefieldPile { pile } => {
                let Some(view) = &observation.battlefield_piles else {
                    return 0;
                };
                view.piles
                    .get(pile.index())
                    .map_or(0, |objects| -(objects.len() as i128))
            }
            Action::KeepPermanentType { object } => observation
                .objects
                .iter()
                .find(|o| o.reference == *object)
                .map_or(0, |permanent| {
                    permanent
                        .power
                        .max(0)
                        .saturating_add(permanent.toughness.max(0))
                }),
            Action::ChooseExplore { graveyard, .. } => {
                if *graveyard {
                    500
                } else {
                    400
                }
            }
            Action::ChooseManifest { .. } => 60,
            Action::ChooseRoomDoor { .. } => 60,
            Action::AnnounceAdventure { .. }
            | Action::AnnounceOmen { .. }
            | Action::AnnounceBack { .. } => 30,
            Action::ChooseManaLotSpend { amount } => 120 + i128::from(*amount != 0),
            Action::ChooseEntryTimestamp { .. } | Action::ChooseEntryReplacementEntrant { .. } => {
                120
            }
            Action::ChooseDrawReplacement { .. }
            | Action::ChooseEmptyHandDrawReplacement { .. }
            | Action::ChooseDrawRedirect { .. }
            | Action::ChooseDrawExileReplacement { .. }
            | Action::ChoosePersistentDrawExile { .. }
            | Action::ChooseFaceDownDrawExile { .. }
            | Action::ChooseDrawLookReplacement { .. }
            | Action::ChooseCyclingDrawExile { .. }
            | Action::ChooseSkipEmptyDrawReplacement { .. }
            | Action::ChooseWinEmptyDrawReplacement { .. }
            | Action::ChooseReplacement { .. }
            | Action::ChooseResolvedDamageReplacement { .. }
            | Action::ChooseResolvedCounterReplacement { .. }
            | Action::ChooseResolvedTokenReplacement { .. }
            | Action::ChooseSelfCounterReplacement { .. }
            | Action::ChooseDamagePrevention { .. }
            | Action::ChooseDamageSource { .. }
            | Action::ChooseStackDamageSource { .. }
            | Action::ChooseDamageEvent { .. } => 120,
            Action::ChooseCreatedToken { .. } => 120,
            Action::ChooseCopiedSagaLore { amount, .. } => 120 + i128::from(*amount),
            Action::ChooseDefiler { pay } => i128::from(!pay),
            Action::ChooseAttackExert { exert } => i128::from(*exert),
            Action::ChooseEnlist { contributor } => contributor
                .and_then(|reference| {
                    observation
                        .objects
                        .iter()
                        .find(|o| o.reference == reference)
                })
                .map_or(0, |object| object.power),
            Action::ChooseEndure { put_counters } => {
                if *put_counters {
                    40
                } else {
                    35
                }
            }
            Action::BeginConvoke
            | Action::BeginImprovise
            | Action::BeginDelve
            | Action::BeginWaterbend
            | Action::BeginCreatureTapPayment
            | Action::BeginOrderedCosts => 40,
            Action::ChooseConvoker { .. }
            | Action::ChooseImproviser { .. }
            | Action::ChooseDelver { .. }
            | Action::ChooseWaterbender { .. }
            | Action::ChooseCreatureTapPayment { .. }
            | Action::ChooseHarmonizer { .. } => 50,
            Action::ChooseMobilizeDefender { .. }
            | Action::ChooseEntryAttackingDefender { .. }
            | Action::ChooseHandDefender { .. } => 50,
            Action::PutHandCreature { .. }
            | Action::PutHandPermanent { .. }
            | Action::PutHandLand { .. }
            | Action::ChooseColorCounter { .. }
            | Action::ChoosePowerDifferenceCreature { .. }
            | Action::ChooseEquipmentRecipient { .. }
            | Action::ChooseLinkedCreature { .. }
            | Action::ChooseArmy { .. }
            | Action::ChooseJace { .. }
            | Action::SelectGraveyardReturn { .. }
            | Action::ChooseGraveyardSourceReturn { .. }
            | Action::ChooseEffectObject { .. }
            | Action::ProcessExiledCard { .. }
            | Action::ProcessExiledPile { .. }
            | Action::AnnounceSourceGrant { .. }
            | Action::SelectLand { .. }
            | Action::SelectResolutionExile { .. } => 50,
            Action::ProliferatePermanent { .. } | Action::ProliferatePlayer { .. } => 50,
            Action::FinishProliferate => 0,
            Action::FinishGraveyardReturn
            | Action::FinishLandSelection
            | Action::FinishEffectChoice => -1,
            Action::DeclineHandEntry | Action::FinishHandSelection | Action::DeclineProcessing => {
                -1
            }
            Action::BottomHandCard { .. } => 10,
            Action::ChooseBlight { pay } => i128::from(*pay) * 40,
            Action::PayBlight { .. } | Action::Blight { .. } => 50,
            Action::ChooseTeamwork { pay } => i128::from(*pay) * 40,
            Action::ChooseTeammate { .. } => 50,
            Action::FinishTeamwork => 100,
            Action::ChooseSaddler { .. } | Action::ChooseCrewer { .. } => 50,
            Action::FinishSaddle | Action::FinishCrew => 100,
            Action::ChooseSourceCounterAmount { amount }
            | Action::ChoosePlayerCounterAmount { amount } => 80 + i128::from((*amount).min(20)),
            Action::ChooseX { value } => {
                if *value != 0 && x_life_budget.is_some_and(|life| i128::from(*value) >= life) {
                    -100
                } else {
                    80 + i128::from((*value).min(20))
                }
            }
            Action::ChooseBeholdType {
                creature_type: kind,
            } => {
                if kind.is_some() {
                    100
                } else {
                    0
                }
            }
            Action::ChooseGift { beneficiary } => {
                if beneficiary.is_some() {
                    40
                } else {
                    0
                }
            }
            Action::ChooseCasualty { pay }
            | Action::ChooseConspire { pay }
            | Action::ChooseOffspring { pay }
            | Action::ChooseLibraryCastPermission { with_counter: pay }
            | Action::ChooseKicker { pay }
            | Action::ChooseWaterbendCost { pay } => {
                if *pay {
                    100
                } else {
                    0
                }
            }
            Action::ChooseKickerCosts { slots } => i128::from(slots.count_ones()) * 100,
            Action::ChooseCollectEvidence { collect } => {
                if *collect {
                    60
                } else {
                    0
                }
            }
            Action::ChooseEvidence { .. } => 50,
            Action::FinishEvidence
            | Action::FinishGraveyardSymbolCost
            | Action::FinishCraftMaterials => 80,
            Action::DeclineEvidence => -10,
            Action::ChooseBargain { sacrifice } => {
                if sacrifice.is_some() {
                    60
                } else {
                    0
                }
            }
            Action::ChooseCastCost { .. }
            | Action::PayCasualty { .. }
            | Action::PayConspire { .. }
            | Action::PaySneakReturn { .. }
            | Action::PayWebSlingingReturn { .. }
            | Action::PayBeamMeUpReturn { .. }
            | Action::ChooseAdditionalCost { .. }
            | Action::ChooseAdditionalLife
            | Action::ChooseCreatureCounterCost { .. } => 60,
            Action::ChooseForageRoute { .. } | Action::ChooseForage { .. } => 60,
            Action::DeclineForage => -10,
            Action::ChooseConniver { .. } => 60,
            Action::SelectStackPayment { .. } => 110,
            Action::ConfirmStackPayments => 100,
            Action::PayResolutionMana { .. } | Action::PayResolutionLife => 100,
            Action::DeclineResolutionMana | Action::DeclineResolutionLife => -1,
            Action::ChooseAuraPlayerAttachment { player } => {
                target_score(&[], Target::Player(*player), 0)
            }
            Action::ChooseAuraAttachment { object } => observation
                .aura_entry
                .as_ref()
                .map_or(0, |entry| aura_score(entry.card, Target::Card(object.card))),
            Action::ChooseHandCard { object: Some(_) }
            | Action::SelectMilled { .. }
            | Action::ChooseRevealedDiscard { .. } => 60,
            Action::ChooseHandCard { object: None } => -1,
            Action::ChooseCastBehold { pay: true } | Action::ChooseBeholdCost { .. } => 70,
            Action::ChooseCastBehold { pay: false } => 0,
            Action::FinishMilledSelection => 0,
            Action::SelectTargetCounter { .. } | Action::SelectTargetPlayerCounter { .. } => 1,
            Action::FinishTargetCounterRemoval => 0,
            Action::RecoverMilled { object } => {
                if object.is_some() {
                    60
                } else {
                    0
                }
            }
            Action::ChooseSearchZones { .. }
            | Action::ChooseHandLibrarySearchZones { .. }
            | Action::OpenCombinedSearchSource { .. } => 50,
            Action::ChooseGraveyardHandLibrarySearchZones {
                graveyard,
                hand,
                library,
            } => {
                if observation
                    .hand_library_search
                    .as_ref()
                    .is_some_and(|search| search.choosing_zones)
                {
                    50 + i128::from(*graveyard) + i128::from(*hand) + i128::from(*library)
                } else {
                    -1
                }
            }
            Action::Concede => -1000,
            Action::ChooseZoneReplacement { .. }
            | Action::OrderDiscardedLibraryTop { .. }
            | Action::ChooseGameLossReplacement { .. }
            | Action::ChooseGameLossDestination { .. }
            | Action::ChooseManaExpiryReplacement { .. }
            | Action::ChooseColorlessManaExpiryReplacement
            | Action::ChooseMeldOrder { .. }
            | Action::ChooseMergeOrder { .. }
            | Action::ChooseMutationPlacement { .. } => 50,
            Action::Sacrifice { .. } => 50,
            Action::DeclineEffectPayment => -1,
            Action::AnnounceFreeCounterGraveyard {
                flash_surcharge: false,
                ..
            }
            | Action::AnnounceFreeGraveyardPermanent {
                flash_surcharge: false,
                ..
            }
            | Action::AnnounceFreeGraveyardAdditionalCosts {
                flash_surcharge: false,
                ..
            }
            | Action::AnnounceFreeFromPermission {
                flash_surcharge: false,
                ..
            }
            | Action::AnnounceFreeWithOrigin {
                flash_surcharge: false,
                ..
            }
            | Action::AnnounceFree {
                flash_surcharge: false,
                ..
            }
            | Action::AnnounceLibraryTop {
                method: CastMethod::Free,
                flash_surcharge: false,
                ..
            } => 81,
            Action::AnnounceFreeCounterGraveyard { .. }
            | Action::AnnounceSourceGraveyard { .. }
            | Action::AnnounceSelectedOutsidePermanent { .. }
            | Action::AnnounceSelectedOutsideSpell { .. }
            | Action::AnnounceFreeGraveyardPermanent { .. }
            | Action::AnnounceFreeGraveyardAdditionalCosts { .. }
            | Action::AnnounceFreeFromPermission { .. }
            | Action::AnnounceFreeWithOrigin { .. }
            | Action::AnnounceFree { .. }
            | Action::AnnounceGrantedFlashback { .. }
            | Action::AnnounceFaceFlashback { .. }
            | Action::AnnounceGrantedZeroFlashback { .. }
            | Action::AnnounceGrantedFixedFlashback { .. }
            | Action::AnnounceGrantedHarmonize { .. }
            | Action::AnnounceCounterGraveyard { .. }
            | Action::AnnounceGraveyardAdditionalCosts { .. }
            | Action::AnnounceGraveyardFace { .. }
            | Action::AnnounceGraveyardFinality { .. }
            | Action::AnnounceGraveyardWithLife { .. }
            | Action::AnnounceSelfGraveyardWithCounter { .. }
            | Action::AnnounceGraveyardPaid { .. }
            | Action::AnnounceJumpStart { .. }
            | Action::AnnounceEscape { .. }
            | Action::AnnounceCast { .. }
            | Action::AnnounceFlashSurcharge { .. }
            | Action::AnnounceGraveyardFlashSurcharge { .. }
            | Action::AnnounceWarp { .. }
            | Action::AnnounceBlitz { .. }
            | Action::AnnounceBlitzWithOrigin { .. }
            | Action::AnnounceDash { .. }
            | Action::AnnounceGrantedWarp { .. }
            | Action::AnnounceDisguise { .. }
            | Action::AnnounceMorph { .. }
            | Action::AnnounceLinkedAlternative { .. }
            | Action::AnnounceDisguiseGraveyard { .. }
            | Action::AnnounceMorphGraveyard { .. }
            | Action::AnnounceSourceGraveyardDisguise { .. }
            | Action::AnnounceSourceGraveyardMorph { .. }
            | Action::AnnounceSneak { .. }
            | Action::AnnounceCleave { .. }
            | Action::AnnounceOverload { .. }
            | Action::AnnounceMutate { .. }
            | Action::AnnounceWebSlinging { .. }
            | Action::AnnounceBeamMeUp { .. }
            | Action::AnnounceDisturb { .. }
            | Action::AnnounceForetold { .. }
            | Action::AnnouncePlotted { .. }
            | Action::AnnouncePlottedFace { .. }
            | Action::AnnounceExile { .. }
            | Action::AnnounceTaxedExile { .. }
            | Action::AnnounceAirbend { .. }
            | Action::AnnounceExileLife { .. }
            | Action::AnnounceExileForZero { .. }
            | Action::AnnounceCounterLimitedZeroCast { .. }
            | Action::AnnounceCastWithManaAlternative { .. }
            | Action::AnnouncePrintedManaAndGraveyardExile { .. }
            | Action::AnnounceEmerge { .. }
            | Action::AnnouncePrintedManaAlternative { .. }
            | Action::AnnounceCastWithTreasureAlternative { .. }
            | Action::AnnounceCastWithEvidenceAlternative { .. }
            | Action::AnnounceLibraryLife { .. }
            | Action::AnnounceLibraryTop { .. }
            | Action::AnnounceExileFree { .. }
            | Action::AnnounceExileFreeWithBottomReplacement { .. }
            | Action::AnnounceLinkedFree { .. }
            | Action::AnnounceLinkedPaid { .. }
            | Action::AnnounceExileAllowance { .. }
            | Action::AnnounceExileAllowanceBlitz { .. }
            | Action::AnnounceExileAllowanceAlternative { .. }
            | Action::AnnounceLinkedWaterbend { .. }
            | Action::AnnounceLinkedExileCounterCost { .. }
            | Action::AnnounceFlashback { .. }
            | Action::AnnounceHarmonize { .. }
            | Action::AnnounceMayhem { .. }
            | Action::AnnounceGrantedMayhem { .. }
            | Action::AnnounceRoom { .. }
            | Action::AnnouncePrototype { .. }
            | Action::AnnounceSplit { .. } => 79,
            Action::AnnouncePlot { .. }
            | Action::SelectOutsideSourcePlay { .. }
            | Action::SelectGrantedOutsidePlay { .. }
            | Action::AnnounceForetell { .. }
            | Action::AnnounceSuspend { .. }
            | Action::AnnounceLibraryTopPlot { .. }
            | Action::BeginFaceUp { .. }
            | Action::BeginFaceUpX { .. }
            | Action::BeginMorphFaceUp { .. }
            | Action::TurnFaceUpRevealing { .. }
            | Action::BeginRoomUnlock { .. } => 40,
            Action::AnnounceActivate { .. }
            | Action::AnnounceExiledCopyGrant { .. }
            | Action::AnnounceAttachedAbility { .. }
            | Action::AnnounceReturnedAuraAbility { .. }
            | Action::AnnouncePlaneswalkerGrant { .. }
            | Action::AnnounceGraveyardGrant { .. }
            | Action::AnnounceArtifactFood { .. }
            | Action::AnnounceCreatureGrant { .. }
            | Action::AnnounceLandGrant { .. }
            | Action::AnnounceSubtypeGrant { .. }
            | Action::AnnounceSelfGrantedAbility { .. }
            | Action::AnnounceRetainedCopyAbility { .. }
            | Action::AnnounceEmbalm { .. }
            | Action::AnnounceBorrowedAbility { .. }
            | Action::AnnounceInheritedAbility { .. }
            | Action::AnnounceGraveyardBorrowedAbility { .. } => 34,
            Action::CancelOutsideSourcePlay => -1,
            Action::PlaySourceGraveyardLand { .. }
            | Action::PlayGrantedGraveyardLand { .. }
            | Action::PlaySelectedOutsideLand => 79,
            Action::AnnounceMana { .. }
            | Action::AnnounceManaWithSacrifice { .. }
            | Action::AnnounceGrantedMana { .. }
            | Action::AnnounceGrantedManaTemplate { .. }
            | Action::AnnounceSelfGrantedMana { .. }
            | Action::AnnounceBorrowedMana { .. }
            | Action::AnnounceInheritedMana { .. }
            | Action::AnnounceGraveyardBorrowedMana { .. } => -2,
            Action::PayCosts { .. }
            | Action::PayPlot { .. }
            | Action::PayForetell { .. }
            | Action::PaySuspend { .. }
            | Action::PayFaceUp { .. }
            | Action::PayRoomUnlock { .. }
            | Action::PayCompanion { .. }
            | Action::PayAttackCost { .. }
            | Action::PayAttackExert { .. }
            | Action::PayEnlist { .. }
            | Action::ChooseAttackReturn { .. }
            | Action::PayBlockCost { .. } => 100,
            Action::ChooseSpellCost { .. } | Action::ChooseActivationCost { .. } => 50,
            Action::ChooseSpellReductionOrder { generic } => 50 - i128::from(*generic),
            Action::ChooseResolutionCost { .. } => {
                if observation
                    .resolution_payment
                    .as_ref()
                    .is_some_and(|request| request.selected_cost.is_some())
                {
                    -2
                } else {
                    50
                }
            }
            Action::ChooseMode { .. }
            | Action::ChooseDungeon { .. }
            | Action::ChooseDungeonRoom { .. } => 50,
            Action::ChooseOutsideCard { .. }
            | Action::ChooseOutsideBasic { .. }
            | Action::ChooseOutsideRevealed { .. }
            | Action::ChooseOutsideEntryReplacement { .. }
            | Action::ChooseOutsideSelfReplacement { .. } => 60,
            Action::CancelOutsideCard | Action::DeclineOutsideCards => -1,
            Action::ChooseSearch { .. }
            | Action::ChooseCombinedOutsideCard { .. }
            | Action::ChooseSearchBattlefield { .. }
            | Action::ChooseSearchGraveyard { .. }
            | Action::ChooseSearchHand { .. }
            | Action::ChooseSearchShuffle { .. }
            | Action::ChooseLegendaryFound { .. } => 60,
            Action::ChooseLegendarySearchZones { library, outside } => {
                60 + i128::from(*library) + i128::from(*outside)
            }
            Action::ChooseSearchDestination { destination } => {
                if *destination == crate::SearchDestination::Hand {
                    60
                } else {
                    0
                }
            }
            Action::FinishSearch => {
                // These single-result searches leave other candidates available
                // as replacements. Finish before considering a different copy.
                if observation
                    .hand_library_search
                    .as_ref()
                    .is_some_and(|search| search.selected.is_some())
                    || observation.zone_search.as_ref().is_some_and(|search| {
                        search.selected.is_some() || search.selected_outside.is_some()
                    })
                {
                    70
                } else {
                    0
                }
            }
            Action::ChooseCreatureType { creature_type } => observation
                .objects
                .iter()
                .filter(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == actor
                        && object.is_creature()
                        && object.has_subtype(creature_type.name())
                })
                .count() as i128,
            Action::ChooseEntryValue {
                value: crate::EntryChoiceValue::CreatureType(typ),
            } => observation
                .objects
                .iter()
                .filter(|object| {
                    (match object.zone {
                        Zone::Hand => object.owner == actor,
                        Zone::Battlefield => object.controller == actor,
                        _ => false,
                    }) && object.has_subtype(typ.name())
                })
                .count() as i128,
            Action::ChooseEntryValue {
                value: crate::EntryChoiceValue::CardName(name),
            } => {
                let looked = observation
                    .entry_value
                    .as_ref()
                    .and_then(|choice| choice.opponent_hand.as_ref());
                observation
                    .objects
                    .iter()
                    .chain(looked.into_iter().flatten())
                    .filter(|object| {
                        name.matches(object.name())
                            && object
                                .card
                                .activations()
                                .iter()
                                .any(|ability| ability.mana_production().is_none())
                    })
                    .map(|object| {
                        if object.controller == actor {
                            -20
                        } else if object.zone == Zone::Battlefield {
                            12
                        } else {
                            8
                        }
                    })
                    .sum()
            }
            Action::ChooseEquipmentAttachment { equipment } => {
                if equipment.is_some() {
                    80
                } else {
                    40
                }
            }
            Action::ChooseEntryValue { .. } => 0,
            Action::ChooseEntryExile { .. } => 60,
            Action::FinishEntryExile => 0,
            Action::ChooseEntryDevour { .. } => -1,
            Action::FinishEntryDevour => 0,
            Action::ChooseEntryRiot { counter } | Action::ChooseEntryUnleash { counter } => {
                i128::from(*counter)
            }
            Action::ChooseEntryTributeOrder { tribute_first } => i128::from(*tribute_first),
            Action::ChooseEntryTribute { pay } => i128::from(*pay),
            Action::ChooseNextEntryCopy { .. } => 60,
            Action::ChooseEntryCopy { object } => {
                // Copying an unchanged as-entry copier grants a fresh choice.
                // Prefer a completed blueprint and decline copy-only loops.
                object
                    .and_then(|reference| {
                        observation
                            .objects
                            .iter()
                            .find(|object| object.reference == reference)
                    })
                    .map_or(0, |object| {
                        if object.card.entry_copy().is_some() {
                            -1
                        } else {
                            60
                        }
                    })
            }
            Action::ChooseEntryBehold { object } => {
                if object.is_some() {
                    80
                } else {
                    40
                }
            }
            Action::ChooseEntryLife { pay } => {
                // Avoid voluntary lethal payment; the example still exercises
                // both branches as life falls during games.
                if *pay
                    && observation.entry_life.as_ref().is_some_and(|entry| {
                        observation.players[actor.index()].life > i128::from(entry.cost) + 4
                    })
                {
                    80
                } else if !*pay {
                    70
                } else {
                    -2
                }
            }
            Action::KeepRole { .. } | Action::KeepLegend { .. } => 100,
            Action::ChooseCompanion { index: Some(_) } => 100,
            Action::ChooseCompanion { index: None } => 0,
            Action::BeginCompanion => 35,
            Action::Keep | Action::FinishOpeningHand => 100,
            Action::BeginOnBattlefield { .. } | Action::RevealOpeningHand { .. } => 110,
            Action::Mulligan => -100,
            Action::AttemptHiddenLinkedDisguise { .. }
            | Action::AttemptHiddenLinkedMorph { .. } => -2,
            Action::PlayLand { .. }
            | Action::PlayTaxedExileLand { .. }
            | Action::PlayExileAllowanceLand { .. }
            | Action::AttemptHiddenLinkedPlay { .. }
            | Action::PlayLinkedFreeLand { .. }
            | Action::PlayLinkedPaidLand { .. }
            | Action::PlayLandBack { .. }
            | Action::PlayPermittedLandBack { .. }
            | Action::PlayResolutionLandBack { .. }
            | Action::PlayCollectedExileLand { .. }
            | Action::PlayGraveyardPermanent {
                permanent_type: crate::PermanentType::Land,
                ..
            } => 90,
            Action::PlayGraveyardPermanent { .. }
            | Action::AnnounceGraveyardBack { .. }
            | Action::AnnounceGraveyardRoom { .. } => 79,
            Action::CastExiledDuringResolution { .. }
            | Action::CastFreeDuringResolution { .. }
            | Action::CastRevealedDuringResolution { .. } => 81,
            Action::FinishResolutionCasts => -1,
            Action::RevealMiracle | Action::RevealDrawnCard => 82,
            Action::DeclineMiracle | Action::DeclineDrawnCardReveal => -1,
            Action::BeginCast { .. } => 80,
            // Once a complete target set is legal, commit it instead of
            // revisiting optional edits (which may otherwise oscillate).
            Action::FinishStackTargets | Action::ChooseSpellCopyOrder { .. } => 100,
            Action::AllocateTargetAmount { amount } => 100 + i128::from(*amount),
            Action::RestoreStackTarget { .. } => -1,
            Action::SetStackTarget { index, target } => observation
                .retarget
                .as_ref()
                .and_then(|r| {
                    let previous = r.item.targets.get(*index as usize)?;
                    r.item.program().map(|(_, p)| {
                        target_score(p, *target, previous.group)
                            - target_score(p, previous.target, previous.group)
                    })
                })
                .unwrap_or(0),
            Action::ChooseTarget { target }
            | Action::ChooseTargetCardType { target, .. }
            | Action::ChooseTargetColor { target, .. } => {
                let Some(item) = &observation.announcing else {
                    return 0;
                };
                if item.kind == StackKind::Spell
                    && let Some(source) = item.source
                    && source.card.aura().is_some()
                {
                    return aura_score(source.card, *target);
                }
                let program = item.program().map(|(_, program)| program).unwrap_or(&[]);
                target_score(
                    program,
                    *target,
                    observation.targeting_group.unwrap_or_default(),
                )
            }
            Action::FinishTargets => 0,
            Action::ChooseMana { production } => mana_score(observation, *production),
            Action::TapGrantedMana { production, .. } => {
                if let Some(request) = &observation.resolution_payment {
                    return resolution_mana_score(request, [0; 6], *production);
                }
                if tap_for_payment {
                    20 + mana_score(observation, *production)
                } else {
                    -5
                }
            }
            Action::ActivateMana {
                production,
                payment,
                ..
            }
            | Action::ActivateBorrowedMana {
                production,
                payment,
                ..
            }
            | Action::ActivateInheritedMana {
                production,
                payment,
                ..
            }
            | Action::ActivateGraveyardBorrowedMana {
                production,
                payment,
                ..
            } => {
                if let Some(request) = &observation.resolution_payment {
                    return resolution_mana_score(request, *payment, *production);
                }
                if tap_for_payment {
                    20 + mana_score(observation, *production)
                } else {
                    -5
                }
            }
            Action::BeginActivate { .. } => 35,
            Action::Activate {
                card,
                ability,
                target,
                ..
            } => {
                let Some(activation) = observation
                    .objects
                    .iter()
                    .find(|object| object.id == *card)
                    .and_then(|object| object.card.activations().get(usize::from(*ability)))
                else {
                    return 0;
                };
                let program = activation.program;
                target
                    .map(|target| target_score(program, target, 0) - 25)
                    .unwrap_or(35)
            }
            Action::Cast { card, target, .. } => {
                let Some(definition) = observation
                    .objects
                    .iter()
                    .find(|o| o.id == *card)
                    .map(|o| o.card)
                    .or_else(|| {
                        observation
                            .known_library_top
                            .iter()
                            .flatten()
                            .find(|top| top.object.card == *card)
                            .map(|top| top.card)
                    })
                else {
                    return 0;
                };
                if definition.aura().is_some() {
                    return target.map(|t| aura_score(definition, t)).unwrap_or(-10);
                }
                if definition.is_creature() || matches!(definition.effect(), Effect::Permanent) {
                    80
                } else {
                    let program = match definition.effect() {
                        Effect::Spell(_, program) => program,
                        _ => &[],
                    };
                    target
                        .map(|target| target_score(program, target, 0))
                        .unwrap_or(70)
                }
            }
            // After a failed declaration, reserve limited defenders for
            // likely mandatory attackers and finish as soon as legal.
            // Printed text is a hint only. The menu decides what is legal.
            Action::FinishAttackers if retry_required_attack => 80,
            Action::Attack { card }
            | Action::AttackPlaneswalker { card, .. }
            | Action::AttackBattle { card, .. } => {
                if retry_required_attack
                    && (observation
                        .must_attack_this_combat
                        .iter()
                        .any(|r| r.card == *card)
                        || observation.objects.iter().any(|o| {
                            o.id == *card
                                && o.card.static_fragments().any(|f| {
                                    matches!(
                                        f,
                                        crate::cards::StaticAbilityFragment::AttacksEachCombat
                                    )
                                })
                        }))
                {
                    70
                } else {
                    60
                }
            }
            Action::Block { .. } => 60,
            Action::ChooseDamageAsUnblocked { accept, .. } => 50 + i128::from(*accept),
            Action::AssignDamage { amount, .. } => amount.saturating_add(50),
            Action::Bottom { .. } | Action::Discard { .. } => 50,
            Action::PutTrigger { .. } => 50,
            Action::ChooseLibraryDestination { .. }
            | Action::ChooseManaValueParity { .. }
            | Action::ChooseLinkedExile { .. } => 50,
            Action::SelectLibrary { .. }
            | Action::ChooseSharedCreature { .. }
            | Action::ChooseEntryBatchCopy { .. }
            | Action::ChooseTransformCopy { .. }
            | Action::ChooseCounterRemoval { .. }
            | Action::ChoosePlayerCounterRemoval { .. } => 60,
            Action::FinishLibrarySelection | Action::OrderLibraryBottom { .. } => 50,
            Action::ArrangeLibrary { destination, .. } => {
                if *destination == crate::LibraryDestination::Top {
                    50
                } else {
                    40
                }
            }
            Action::ChooseOptional { accept } => {
                if *accept {
                    50
                } else {
                    0
                }
            }
            Action::TapMana { card } => {
                if let Some(request) = &observation.resolution_payment {
                    let mut production = [0; 6];
                    let Some(object) = observation.objects.iter().find(|o| o.id == *card) else {
                        return -2;
                    };
                    let color = if !object.card.is_land() && object.card.mana_color().is_some() {
                        object.card.mana_color()
                    } else if object.kinds & 2 != 0 {
                        ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                            .iter()
                            .position(|subtype| object.has_subtype(subtype))
                            .or(object.card.mana_color())
                    } else {
                        object.card.mana_color()
                    };
                    let Some(unit) = color.and_then(|i| production.get_mut(i)) else {
                        return -2;
                    };
                    *unit = 1;
                    return resolution_mana_score(request, [0; 6], production);
                }
                if tap_for_payment { 10 } else { -20 }
            }
            Action::ChooseEntryReplacement { source, intrinsic } => {
                let Some(effect) = observation.entry_replacement.as_ref().and_then(|entry| {
                    entry
                        .effects
                        .iter()
                        .find(|effect| effect.source == *source && effect.intrinsic == *intrinsic)
                }) else {
                    return 0;
                };
                if effect.kind == crate::EntryTapKind::Untapped {
                    5
                } else {
                    10
                }
            }
            Action::ChooseToken { .. } => 10,
            Action::ChooseKeyword { .. }
            | Action::ChooseSourceCounterKind { .. }
            | Action::ChooseTargetCounterKindToPut { .. }
            | Action::ChooseEntrantCounterKind { .. }
            | Action::ChooseTargetExistingCounterKindToPut { .. }
            | Action::AdjustTargetCounter { .. }
            | Action::ChooseResolutionColor { .. }
            | Action::ChooseResolutionColors { .. }
            | Action::ChooseResolutionCardType { .. }
            | Action::ChooseBasicLandType { .. }
            | Action::ReplaceColorWord { .. }
            | Action::ReplaceLandWord { .. }
            | Action::ChoosePermanentType { .. }
            | Action::ChoosePowerThreshold { .. }
            | Action::ChooseSacrificeNumber { .. } => 10,
            Action::CancelAttackDeclaration
            | Action::AbortAttackPayment
            | Action::CancelBlockDeclaration
            | Action::AbortBlockPayment
            | Action::AbortFaceUpPayment
            | Action::AbortCompanion
            | Action::AbortRoomUnlock => -100,
            Action::Pass
            | Action::FinishAttackers
            | Action::FinishBlockers
            | Action::FinishAdditionalCostGroup => 0,
        }
    };
    actions
        .iter()
        .enumerate()
        .filter(|(_, action)| attempts.allows(action))
        .max_by_key(|(_, a)| score(a))
        .map_or(actions.len(), |(i, _)| i)
}

fn mana_score(observation: &crate::Observation, production: crate::Mana) -> i128 {
    let pool = observation.players[observation.viewer.index()].mana;
    observation
        .objects
        .iter()
        .filter(|object| object.owner == observation.viewer && object.zone == Zone::Hand)
        .map(|object| {
            let (required, _) = object.card.cost();
            (0..6)
                .map(|index| {
                    required[index]
                        .saturating_sub(pool[index])
                        .min(production[index]) as i128
                })
                .sum()
        })
        .max()
        .unwrap_or(0)
}
