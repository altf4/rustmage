use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

use crate::support::*;

const REMOVE_SMALL_CREATURE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerPlusToughnessAtMost(5),
        }),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};

const MILL_DEFENDER_COUNT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Mill(
            PlayerSet::Opponent,
            MillAmount::Amount(AmountValue::Stat(
                StatValue::ControlledCreatureKeywordCount(Keywords::DEFENDER),
            )),
        )],
    ),
    ..CardRules::EMPTY
};

const PREVENT_OPPONENT_GAIN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentsCantGainLife],
    }],
    ..CardRules::EMPTY
};

const GAIN_ON_BOTH_SIDES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Each,
            AmountValue::Fixed(2),
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn combined_stats_use_signed_values_and_are_rechecked_at_resolution() {
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &REMOVE_SMALL_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, Card::LightningBolt, Zone::Hand);
    let over_limit = spawn(
        &mut game,
        player.other(),
        Card::HillGiant,
        Zone::Battlefield,
    );
    let exact_limit = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    game.state.objects[exact_limit as usize].growth = Stats {
        power: -3,
        toughness: 4,
    };

    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(over_limit),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(exact_limit),
        },
    );
    pay(&mut game);

    let mut changed = game.clone();
    changed.state.objects[exact_limit as usize].growth.power += 1;
    settle(&mut changed);
    assert_eq!(changed.object_view(exact_limit).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(exact_limit).zone, Zone::Graveyard);
}

#[test]
fn keyword_amount_reads_live_control_and_excludes_phased_objects() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &MILL_DEFENDER_COUNT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    let stolen = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    let phased = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let opposing = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    for defender in [stolen, phased, opposing] {
        game.state.objects[defender as usize].gained_keywords = Keywords::DEFENDER;
    }
    spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    cast(&mut game, spell, None);
    game.change_controller(game.object_ref(stolen), player);
    game.phase_out_batch(&[phased]);

    let before = game.state.players[player.other().index()].library.len();
    settle(&mut game);
    assert_eq!(
        game.state.players[player.other().index()].library.len(),
        before - 1
    );
}

#[test]
fn opponents_life_gain_prohibition_follows_control_and_departure() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PREVENT_OPPONENT_GAIN),
        (Card::Divination, &GAIN_ON_BOTH_SIDES),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    cast(&mut game, spell, None);
    let snapshot = game.snapshot();

    for (change_control, leave_play, expected) in [
        (false, false, [22, 20]),
        (true, false, [20, 22]),
        (false, true, [22, 22]),
    ] {
        game.restore(&snapshot).unwrap();
        if change_control {
            game.change_controller(game.object_ref(provider), player.other());
        }
        if leave_play {
            game.move_object(provider, Zone::Graveyard);
        }
        settle(&mut game);
        assert_eq!(
            game.state
                .players
                .iter()
                .map(|row| row.life)
                .collect::<Vec<_>>(),
            expected
        );
    }
}
