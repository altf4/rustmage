//! A nontargeted loyalty removal mode uses current planeswalker types.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WALKERS: BattlefieldFilter = BattlefieldFilter {
    kinds: 64,
    relation: -1,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Remove loyalty",
            targets: TargetPlan::NONE,
            program: &[Instruction::RemovePermanentGroupCounters {
                // Both alternatives can match one permanent.
                filters: &[WALKERS, WALKERS],
                kind: CounterKind::Loyalty,
                amount: 2,
            }],
        },
        SpellMode {
            text: "Shrink creatures",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowCreatures {
                filter: CreatureFilter {
                    relation: -1,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                power: -2,
                toughness: -2,
            }],
        },
    ]),
    ..CardRules::EMPTY
};

#[test]
fn each_planeswalker_loses_loyalty_once_and_zero_loyalty_sends_it_to_graveyard() {
    let spell = Card::from_name("Drown in Ichor").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SWEEP)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let ally = put(
            &mut game,
            player,
            "Elspeth, Storm Slayer",
            Zone::Battlefield,
        );
        let enemy = put(
            &mut game,
            player.other(),
            "Elspeth, Storm Slayer",
            Zone::Battlefield,
        );
        let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let card = spawn(&mut game, player, spell, Zone::Hand);
        game.add_counter(ally, CounterKind::Loyalty, 5);
        game.add_counter(enemy, CounterKind::Loyalty, 1);
        game.add_counter(enemy, CounterKind::Charge, 2);
        game.add_counter(bear, CounterKind::Loyalty, 3);
        game.state.objects[enemy as usize].gained_keywords = Keywords::HEXPROOF;

        act(&mut game, Action::AnnounceCast { card });
        let selection = Action::ChooseMode { mode: 0 };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == selection)
            .unwrap();
        let saved = game.snapshot();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, selection);
        pay(&mut game);
        pay(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());

        let observe_result = |g: &mut Game| {
            // This walker entered after mode selection; it still loses loyalty.
            let late = put(
                g,
                player.other(),
                "Jace, the Perfected Mind",
                Zone::Battlefield,
            );
            g.add_counter(late, CounterKind::Loyalty, 3);
            g.add_counter(late, CounterKind::Charge, 4);
            assert!(g.state.stack.last().unwrap().targets.is_empty());
            settle(g);
            assert_eq!(g.counter_count(ally, CounterKind::Loyalty), 3);
            assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
            assert_eq!(g.counter_count(late, CounterKind::Loyalty), 1);
            assert_eq!(g.counter_count(late, CounterKind::Charge), 4);
            assert_eq!(g.counter_count(bear, CounterKind::Loyalty), 3);
            assert_eq!(g.object_view(bear).damage, 0);
        };
        observe_result(&mut game);
        observe_result(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());

        indexed.restore(&saved).unwrap();
        act(&mut indexed, Action::ChooseMode { mode: 1 });
        pay(&mut indexed);
        settle(&mut indexed);
        assert_eq!(indexed.counter_count(ally, CounterKind::Loyalty), 5);
        assert_eq!(indexed.counter_count(enemy, CounterKind::Loyalty), 1);
        assert_eq!(indexed.object_view(bear).zone, Zone::Graveyard);
    }
}
