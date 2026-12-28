//! Amonkhet damage and counter replacement rules.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DAMAGE_TO_COUNTERS: ReplacementSpec =
    ReplacementSpec::ReplaceControlledNoncombatDamageToOpposingCreaturesWithCounters;

const MAGE: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DAMAGE_TO_COUNTERS)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DAMAGE_TO_COUNTERS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const INSULT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DamageCannotBePreventedThisTurn,
            Instruction::DoubleControlledDamageThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opposing_creature_gets_counters_instead_of_lifelink_deathtouch_damage() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let dealer = put(&mut game, player, "Vampire Nighthawk", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    let spell = put(&mut game, player, "Bite Down", Zone::Hand);

    let life = game.observe(player).players[player.index()].life;
    announce(
        &mut game,
        spell,
        &[Target::Card(dealer), Target::Card(recipient)],
    );
    settle(&mut game);

    assert_eq!(
        game.counter_count(recipient, CounterKind::MinusOne),
        2,
        "noncombat damage to the opposing creature must become counters"
    );
    assert_eq!(game.object_view(recipient).zone, Zone::Battlefield);
    assert_eq!(game.object_view(recipient).damage, 0);
    assert_eq!(game.observe(player).players[player.index()].life, life);
}

#[test]
fn resolved_damage_doublers_stack_for_their_controller() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Divination").unwrap(), &INSULT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    for _ in 0..2 {
        let effect = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, effect, None);
        settle(&mut game);
        assert_eq!(game.object_view(effect).zone, Zone::Graveyard);
    }

    let life = game.observe(opponent).players[opponent.index()].life;
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(opponent)));
    for _ in 0..2 {
        act(&mut game, Action::Pass);
    }
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseResolvedDamageReplacement { .. }))
    {
        act(&mut game, action);
    }
    settle(&mut game);
    assert_eq!(
        game.observe(opponent).players[opponent.index()].life,
        life - 8,
        "each resolved effect doubles the controlled spell's damage once"
    );
}

#[test]
fn prevented_damage_and_prohibited_counters_do_not_create_damage_or_counter_receipts() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let mage = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    game.add_counter(recipient, CounterKind::Shield, 1);
    let shield = game.object_ref(recipient);
    let replace = Action::ChooseReplacement {
        source: game.object_ref(mage),
        ability: 0,
    };
    let prevent = Action::ChooseDamagePrevention {
        source: shield,
        prevention: DamagePreventionKind::ShieldCounter,
    };
    let mut prohibited = game.clone();
    put(&mut prohibited, opponent, "Solemnity", Zone::Battlefield);

    for (mut branch, choice, minus, shields) in [
        (game.clone(), prevent, 0, 0),
        (game, replace.clone(), 2, 1),
        (prohibited, replace, 0, 1),
    ] {
        let shock = put(&mut branch, player, "Shock", Zone::Hand);
        cast(&mut branch, shock, Some(Target::Card(recipient)));
        act(&mut branch, Action::Pass);
        act(&mut branch, Action::Pass);
        assert_eq!(branch.actor(), Some(opponent));
        act(&mut branch, choice);
        settle(&mut branch);
        assert_eq!(
            branch.counter_count(recipient, CounterKind::MinusOne),
            minus
        );
        assert_eq!(
            branch.counter_count(recipient, CounterKind::Shield),
            shields
        );
        assert_eq!(branch.object_view(recipient).damage, 0);
    }
}

#[test]
fn opposing_fight_spell_uses_each_dealers_controller() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MAGE)]);
    let mage_controller = Player::P1;
    let opponent = mage_controller.other();
    let mut game = scenario(opponent);
    put(
        &mut game,
        mage_controller,
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let dealer = put(
        &mut game,
        mage_controller,
        "Vampire Nighthawk",
        Zone::Battlefield,
    );
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    let fight = put(&mut game, opponent, "Prey Upon", Zone::Hand);
    announce(
        &mut game,
        fight,
        &[Target::Card(recipient), Target::Card(dealer)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(dealer).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(recipient, CounterKind::MinusOne), 2);
    assert_eq!(game.object_view(recipient).damage, 0);
}

#[test]
fn sacrificed_stolen_source_retains_its_last_controller_for_damage_replacement() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let fanatic = put(&mut game, opponent, "Mogg Fanatic", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    let theft = put(&mut game, player, "Act of Treason", Zone::Hand);
    cast(&mut game, theft, Some(Target::Card(fanatic)));
    settle(&mut game);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: fanatic,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(fanatic).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::MinusOne), 1);
    assert_eq!(game.object_view(recipient).damage, 0);
}

#[test]
fn damage_batch_commits_all_actual_counter_placements_together() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::CounterBatchPlacedByYou {
                kind: CounterKind::MinusOne,
                filter: CountFilter {
                    zone: CountZone::Battlefield,
                    relation: -1,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &MAGE), (card("Short Bow"), &WATCHER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    // A wide board shares one counter-placement event. The mage remains
    // present until the entire damage batch is complete.
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    put(&mut game, opponent, "Doubling Season", Zone::Battlefield);
    let ally = put(&mut game, player, "Gigantosaurus", Zone::Battlefield);
    let recipients: Vec<_> = (0..32)
        .map(|_| put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield))
        .collect();
    let pyroclasm = put(&mut game, player, "Pyroclasm", Zone::Hand);
    cast(&mut game, pyroclasm, None);
    settle(&mut game);

    for recipient in recipients {
        assert_eq!(game.counter_count(recipient, CounterKind::MinusOne), 4);
        assert_eq!(game.object_view(recipient).damage, 0);
    }
    assert_eq!(game.counter_count(ally, CounterKind::MinusOne), 0);
    assert_eq!(game.object_view(ally).damage, 2);
    assert_eq!(
        game.observe(player).players[player.index()].cards_drawn_this_turn,
        1
    );
}
