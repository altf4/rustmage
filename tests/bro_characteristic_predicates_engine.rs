//! Prospective targets and simultaneous entries use the relevant live characteristics.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PROXY: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::ManaValueAtMostSourcePower,
        }),
        program: &[Instruction::Exile],
    }],
    ..CardRules::EMPTY
};

const WELCOME: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::FilteredEntersBatchYou {
            predicate: EntryPredicate::CreatureManaValueAtMost(3),
            other: false,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_mana_ceiling_reads_signed_current_or_last_known_source_power() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROXY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
    let two = spawn(&mut game, p, Card::GrizzlyBears, Zone::Graveyard);
    let zero = spawn(&mut game, p, Card::Forest, Zone::Graveyard);
    let four = spawn(&mut game, p, Card::HillGiant, Zone::Graveyard);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(four),
        },
    );
    let before = game.snapshot();
    for (target, power, leave, exiled) in [
        (two, 2, true, true),
        (two, 1, true, false),
        (two, 1, false, false),
        (zero, -1, true, false),
        (zero, -1, false, false),
        (zero, 0, true, true),
    ] {
        let mut branch = game.clone();
        branch.restore(&before).unwrap();
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        branch.state.objects[source as usize].growth.power = power - 2;
        if leave {
            branch.move_object(source, Zone::Hand);
        }
        settle(&mut branch);
        assert_eq!(branch.object_view(target).zone == Zone::Exile, exiled);
    }
}

#[test]
fn qualifying_mana_values_share_one_batch_trigger_and_own_turn_history() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WELCOME)]);
    let p = Player::P0;
    let mut game = scenario(p);
    spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let first = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let second = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let third = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let expensive = spawn(
        &mut game,
        p,
        Card::from_name("Gigantosaurus").unwrap(),
        Zone::Hand,
    );
    let foreign = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Hand);
    for (group, count) in [
        (vec![foreign], 0),
        (vec![expensive], 0),
        (vec![first, second], 1),
        (vec![third], 1),
    ] {
        let moves = group
            .iter()
            .map(|&id| game.entry_move(id, Zone::Battlefield, false))
            .collect();
        game.stage_entries(moves, None);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, count);
    }
}
