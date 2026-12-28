use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const STORMTAMER_RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(
            TargetRule::SpellOrAbilityTargetsYouOrControlledCreature,
        )),
        program: &[Instruction::Counter],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const ONE_PLAYER: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Player {
    opponent_only: false,
}));
const TARGETED_ACTIVATION: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        targets: ONE_PLAYER,
        program: &[Instruction::LoseLife(PlayerSet::Targeted, 1)],
        cost: ActivationCost::ZERO,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});
const TWO_CREATURES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[CREATURE, CREATURE]),
        &[Instruction::ReturnAllTargetsToHand],
    ),
    ..CardRules::EMPTY
};

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn stack_incidence_admits_a_paid_counter_of_an_activated_ability_targeting_you() {
    let defender = Card::from_name("Cerulean Drake").unwrap();
    let _rules = fixture_rules::activate(&[
        (defender, &STORMTAMER_RULES),
        (Card::GrizzlyBears, &TARGETED_ACTIVATION),
    ]);
    let attacker = Player::P0;
    let player = attacker.other();
    let mut game = scenario(attacker);
    let guard = spawn(&mut game, player, defender, Zone::Battlefield);
    let source = spawn(&mut game, attacker, Card::GrizzlyBears, Zone::Battlefield);
    act(&mut game, activation(source));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let attack_id = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    act(&mut game, activation(guard));
    let action = Action::ChooseTarget {
        target: Target::Stack(attack_id),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|option| option == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    pay(&mut game);
    assert_eq!(game.object_view(guard).zone, Zone::Graveyard);
    let player_life = game.state.players[player.index()].life;
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, player_life);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}

#[test]
fn sacrificing_the_only_qualifying_creature_unbinds_the_counter_but_the_second_target_survives() {
    let defender = Card::from_name("Cerulean Drake").unwrap();
    let _rules =
        fixture_rules::activate(&[(defender, &STORMTAMER_RULES), (Card::Shock, &TWO_CREATURES)]);
    let attacker = Player::P0;
    let player = attacker.other();
    let mut game = scenario(attacker);
    let guard = spawn(&mut game, player, defender, Zone::Battlefield);
    let other = spawn(&mut game, attacker, Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut game, attacker, Card::Shock, Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(guard), Target::Card(other)],
    );
    act(&mut game, Action::Pass);

    let mut changed_control = game.clone();
    changed_control.change_controller(changed_control.object_ref(guard), attacker);
    let comparison_guard = spawn(&mut changed_control, player, defender, Zone::Battlefield);
    reject(&mut changed_control, activation(comparison_guard));

    act(&mut game, activation(guard));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    pay(&mut game);
    assert_eq!(game.object_view(guard).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
}
