use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CONTROLLED_CREATURES: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};
const PAIR: StatValue = StatValue::AtLeast {
    value: &StatValue::Sum(&[
        StatValue::AtLeast {
            value: &StatValue::NamedCount {
                filter: CONTROLLED_CREATURES,
                name: "Grizzly Bears",
            },
            minimum: 1,
        },
        StatValue::AtLeast {
            value: &StatValue::NamedCount {
                filter: CONTROLLED_CREATURES,
                name: "Goblin Piker",
            },
            minimum: 1,
        },
    ]),
    minimum: 2,
};
const WORKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: 32,
            amount: &StatValue::Sum(&[StatValue::Fixed(1), PAIR, PAIR]),
        })],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn add_colorless(card: CardId, amount: u32) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: [0, 0, 0, 0, 0, amount],
    }
}

#[test]
fn producing_and_funding_check_each_distinct_controlled_creature_name() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Candy Trail").unwrap(), &WORKER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
        let worker = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let missing = put(&mut game, player.other(), "Goblin Piker", Zone::Battlefield);
        let spell = put(&mut game, player, "Solemn Simulacrum", Zone::Hand);
        let mut before = game.clone();
        reject(&mut before, Action::AnnounceCast { card: spell });
        reject(&mut before, add_colorless(worker, 3));
        act(&mut before, add_colorless(worker, 1));
        assert_eq!(before.state.players[player.index()].mana[5], 2);

        game.change_controller(game.object_ref(missing), player);
        act(&mut game, Action::AnnounceCast { card: spell });
        let saved = game.snapshot();
        let action = add_colorless(worker, 3);
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|candidate| *candidate == action)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        reject(&mut game, add_colorless(worker, 1));
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        pay(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        indexed.restore(&saved).unwrap();
        assert!(!indexed.object_view(worker).tapped);
    }
}
