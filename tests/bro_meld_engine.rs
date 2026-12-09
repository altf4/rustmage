//! Meld requirements are checked at the time specified by the resolving effect.
use crate::support::*;
use rustmage as _;
use rustmage_core::PermanentType;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LAND: MeldPair = MeldPair {
    source: Card::from_catalogue_id(4846),
    partner: Card::Forest,
    combined: Card::from_catalogue_id(3344),
};
const ARTIFACT: MeldPair = MeldPair {
    partner: Card::from_catalogue_id(1802),
    ..LAND
};
const ATTACKERS: MeldPair = MeldPair {
    partner: Card::from_catalogue_id(1443),
    ..LAND
};
const CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    ..CardRules::EMPTY
};
const RESULT: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    extras: &CardExtras {
        meld_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const LAND_SOURCE: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::OwnSourceAndNamedPermanent {
                partner: LAND.partner,
                kind: PermanentType::Land,
            },
            event: &TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Graveyard,
                        relation: 0,
                        kind: 2,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: true,
                    }),
                    minimum: Some(4),
                    maximum: None,
                },
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MeldIfOwned(
            LAND,
            MeldCondition::OwnedPair(PermanentType::Land),
        )],
    }],
    ..CREATURE
};
const ARTIFACT_SOURCE: CardRules = CardRules {
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 7,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MeldIfOwned(
            ARTIFACT,
            MeldCondition::OwnedPair(PermanentType::Artifact),
        )],
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }],
    ..CREATURE
};
const ATTACK_SOURCE: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::MeldIfOwned(
            ATTACKERS,
            MeldCondition::AttackingPair,
        )],
    }],
    ..CREATURE
};

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn select_partner(game: &mut Game, partner: CardId) {
    let object = game.object_ref(partner);
    act(game, Action::ChooseEffectObject { object });
}

#[test]
fn upkeep_meld_rechecks_graveyard_and_ownership_of_the_named_land() {
    let _rules = fixture_rules::activate(&[(LAND.source, &LAND_SOURCE), (LAND.combined, &RESULT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, LAND.source, Zone::Battlefield);
    let partner = spawn(&mut game, player, LAND.partner, Zone::Battlefield);
    for _ in 0..3 {
        spawn(&mut game, player, Card::Plains, Zone::Graveyard);
    }
    let mut below = game.clone();
    below.begin_step(Step::Upkeep);
    below.prepare_triggers();
    assert!(below.state.stack.is_empty());

    let fourth = spawn(&mut game, player, Card::Plains, Zone::Graveyard);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    for missing in [fourth, partner, source] {
        let mut changed = game.clone();
        changed.move_object(missing, Zone::Exile);
        settle(&mut changed);
        assert!(changed.observe(player).melded_permanents.is_empty());
        for remaining in [source, partner].into_iter().filter(|id| *id != missing) {
            assert_eq!(changed.object_view(remaining).zone, Zone::Battlefield);
        }
    }
    resolve_top(&mut game);
    select_partner(&mut game, partner);
    settle(&mut game);
    assert_eq!(game.object_view(source).card, LAND.combined);
    assert!(!game.object_view(source).tapped);
    assert_eq!(
        game.observe(player).melded_permanents[0].front_cards,
        [LAND.source, LAND.partner]
    );
}

#[test]
fn artifact_meld_can_be_activated_without_a_partner_and_uses_ownership_at_resolution() {
    let _rules = fixture_rules::activate(&[
        (ARTIFACT.source, &ARTIFACT_SOURCE),
        (ARTIFACT.combined, &RESULT),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, ARTIFACT.source, Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    let mut absent = game.clone();
    settle(&mut absent);
    assert_eq!(absent.object_view(source).card, ARTIFACT.source);
    assert_eq!(absent.object_view(source).zone, Zone::Battlefield);

    let stolen = spawn(
        &mut game,
        player.other(),
        ARTIFACT.partner,
        Zone::Battlefield,
    );
    game.state.objects[stolen as usize].controller = player;
    let borrowed = game.clone();
    let valid = spawn(&mut game, player, ARTIFACT.partner, Zone::Battlefield);
    resolve_top(&mut game);
    let wrong = Action::ChooseEffectObject {
        object: game.object_ref(stolen),
    };
    reject(&mut game, wrong);
    select_partner(&mut game, valid);
    settle(&mut game);
    assert_eq!(game.object_view(source).card, ARTIFACT.combined);
    assert_eq!(game.object_view(stolen).zone, Zone::Battlefield);
    let mut borrowed = borrowed;
    settle(&mut borrowed);
    assert_eq!(borrowed.object_view(source).zone, Zone::Battlefield);
    assert_eq!(borrowed.object_view(stolen).zone, Zone::Battlefield);
}

#[test]
fn attacking_meld_requires_both_attackers_and_enters_against_a_chosen_defender() {
    let _rules = fixture_rules::activate(&[
        (ATTACKERS.source, &ATTACK_SOURCE),
        (ATTACKERS.partner, &CREATURE),
        (ATTACKERS.combined, &RESULT),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, ATTACKERS.source, Zone::Battlefield);
    let partner = spawn(&mut game, player, ATTACKERS.partner, Zone::Battlefield);
    let walker = put(
        &mut game,
        player.other(),
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    for _ in 0..4 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::Attack { card: source });
    let mut alone = game.clone();
    act(&mut alone, Action::FinishAttackers);
    settle(&mut alone);
    assert_eq!(alone.object_view(source).card, ATTACKERS.source);
    assert_eq!(alone.object_view(partner).zone, Zone::Battlefield);
    act(&mut game, Action::Attack { card: partner });
    act(&mut game, Action::FinishAttackers);
    resolve_top(&mut game);
    select_partner(&mut game, partner);

    let defender = CombatDefender::Planeswalker(game.object_ref(walker));
    let choose = Action::ChooseEntryAttackingDefender { defender };
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, choose);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(source).card, ATTACKERS.combined);
    assert!(game.object_view(source).tapped);
    assert_eq!(game.state.attackers.len(), 1);
    assert_eq!(game.state.attackers[0].card, source);
    assert_eq!(game.state.attackers[0].defender, Some(defender));
    assert!(game.state.stack.is_empty());

    indexed.restore(&before).unwrap();
    let other = CombatDefender::Player(player.other());
    act(
        &mut indexed,
        Action::ChooseEntryAttackingDefender { defender: other },
    );
    assert_eq!(indexed.state.attackers[0].defender, Some(other));
    assert_eq!(game.state.attackers[0].defender, Some(defender));
}
