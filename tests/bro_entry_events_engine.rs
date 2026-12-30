use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::CreaturePowerEqualsToughness),
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Enters {
                relation: CastRelation::Opponent,
                other: false,
                predicate: EntryPredicate::NonbasicLand,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandCardsEnterYourGraveyard,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(2)],
        },
    ],
    ..CardRules::EMPTY
};
const MILL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::mill(PlayerSet::Each, 3)]),
    ..CardRules::EMPTY
};
const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Discard {
            players: PlayerSet::Each,
            amount: DiscardAmount::Hand,
            remember: None,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn equal_stats_and_opposing_nonbasic_land_entries_match_the_effective_entrant() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Candy Trail").unwrap(), &OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Candy Trail", Zone::Battlefield);
    for (owner, name, gained) in [
        (player, "Forest", false),
        (player, "Evolving Wilds", false),
        (player.other(), "Island", false),
        (player.other(), "Evolving Wilds", true),
        (player.other(), "Grizzly Bears", false),
        (player, "Goblin Piker", false),
        (player, "Grizzly Bears", true),
    ] {
        let life = game.state.players[player.index()].life;
        let card = put(&mut game, owner, name, Zone::Hand);
        game.move_object(card, Zone::Battlefield);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            life + i128::from(gained),
            "{name}"
        );
    }
}

#[test]
fn one_land_arrival_trigger_per_batch_across_library_hand_and_battlefield() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Candy Trail").unwrap(), &OBSERVER),
        (Card::from_name("Opt").unwrap(), &MILL),
        (Card::from_name("Shock").unwrap(), &DISCARD),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let mill = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, mill, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    let island = put(&mut game, player, "Island", Zone::Hand);
    let forest = put(&mut game, player, "Forest", Zone::Hand);
    let mountain = put(&mut game, player.other(), "Mountain", Zone::Hand);
    let discard = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, discard, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for card in [island, forest, mountain] {
        act(&mut game, Action::Discard { card });
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 24);
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    game.change_controller(game.object_ref(land), player.other());
    game.move_object(land, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 26);
}
