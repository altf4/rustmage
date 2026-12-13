//! Public counter marks belong to an exact exile, independently of the effect that placed them.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const MARK: CounterKind = CounterKind::Page;
const STUDY_TOP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
            },
            Instruction::IfExiledLibraryCard {
                land: true,
                skip: 2,
            },
            Instruction::ReturnExiledResultToHands,
            Instruction::Skip(1),
            Instruction::PutCountersOnRememberedExiles {
                kind: MARK,
                amount: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const RESEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::ChosenX,
            },
            Instruction::PutCountersOnRememberedExiles {
                kind: MARK,
                amount: 1,
            },
            Instruction::MayReturnOwnedCounteredExileToHand(MARK),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COUNT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokensThenCounters {
            token: Card::SosFractalToken,
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Stat(StatValue::DistinctManaValuesWithCounter {
                filter: CountFilter {
                    zone: CountZone::Exile,
                    relation: 0,
                    kind: 0,
                    exclude: 2,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: true,
                },
                counter: MARK,
            }),
        }],
    ),
    ..CardRules::EMPTY
};

fn research(game: &mut Game, p: Player, x: u32) {
    let spell = put(game, p, "Divination", Zone::Hand);
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseX { value: x });
    pay(game);
    for _ in 0..6 {
        if matches!(game.state.pending, Pending::EffectChoice { .. }) {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("missing public exile choice");
}

#[test]
fn mark_then_retrieve_uses_all_owned_marked_exiles_even_when_x_is_zero() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (opt, &STUDY_TOP),
        (Card::Divination, &RESEARCH),
        (Card::Shock, &COUNT),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let old = put(&mut game, p, "Goblin Piker", Zone::Library);
        let mark = spawn(&mut game, p, opt, Zone::Hand);
        cast(&mut game, mark, None);
        settle(&mut game);
        assert_eq!(game.object_view(old).zone, Zone::Exile);
        assert_eq!(game.counter_count(old, MARK), 1);
        let land = put(&mut game, p, "Mountain", Zone::Library);
        let mark = spawn(&mut game, p, opt, Zone::Hand);
        cast(&mut game, mark, None);
        settle(&mut game);
        assert_eq!(game.object_view(land).zone, Zone::Hand);
        assert_eq!(game.counter_count(land, MARK), 0);

        let duplicate_value = put(&mut game, p, "Grizzly Bears", Zone::Library);
        let other_value = put(&mut game, p, "Hill Giant", Zone::Library);
        let marked_land = put(&mut game, p, "Island", Zone::Library);
        let foreign = put(&mut game, p.other(), "Shock", Zone::Exile);
        game.add_counter(foreign, MARK, 1);
        let unmarked = put(&mut game, p, "Savannah Lions", Zone::Exile);
        game.add_counter(unmarked, CounterKind::Charge, 1);
        research(&mut game, p, 3);
        for id in [duplicate_value, other_value, marked_land] {
            assert_eq!(game.object_view(id).zone, Zone::Exile);
            assert_eq!(game.counter_count(id, MARK), 1);
        }
        let foreign_choice = Action::ChooseEffectObject {
            object: game.object_ref(foreign),
        };
        let unmarked_choice = Action::ChooseEffectObject {
            object: game.object_ref(unmarked),
        };
        reject(&mut game, foreign_choice);
        reject(&mut game, unmarked_choice);
        act(&mut game, Action::ChooseOptional { accept: false });
        settle(&mut game);

        let spell = put(&mut game, p, "Shock", Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        let tokens = game
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.card == Card::SosFractalToken && o.zone == Zone::Battlefield)
            .map(|(id, _)| id as CardId)
            .collect::<Vec<_>>();
        assert_eq!(tokens.len(), 1);
        assert_eq!(game.counter_count(tokens[0], CounterKind::PlusOne), 2);

        let remaining_library = game.state.players[p.index()].library.clone();
        research(&mut game, p, 0);
        assert_eq!(game.state.players[p.index()].library, remaining_library);
        let choice = Action::ChooseEffectObject {
            object: game.object_ref(old),
        };
        let saved = game.snapshot();
        let mut other = game.clone();
        let index = other
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        other.apply_index(p, other.revision(), index).unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), other.snapshot());
        settle(&mut game);
        assert_eq!(game.object_view(old).zone, Zone::Hand);
        assert_eq!(game.counter_count(old, MARK), 0);
        other.restore(&saved).unwrap();
        let land_choice = Action::ChooseEffectObject {
            object: other.object_ref(marked_land),
        };
        act(&mut other, land_choice);
        settle(&mut other);
        assert_eq!(other.object_view(marked_land).zone, Zone::Hand);
        assert_eq!(game.object_view(marked_land).zone, Zone::Exile);
    }
}
