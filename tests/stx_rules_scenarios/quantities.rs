use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const TOKEN: Card = Card::from_catalogue_id(5347);
const DEVOUR: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    extras: &CardExtras {
        devour: Some(DevourSpec {
            kinds: 2,
            counters_per_permanent: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const MAKE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: TOKEN,
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::Book,
                amount: AmountValue::Stat(StatValue::GRAVEYARD_CARDS),
            },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::Study,
                amount: AmountValue::ControllerLibrarySize,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn remembered_token_counts_are_sampled_after_all_as_entry_sacrifices() {
    let _fixture = fixture_rules::activate(&[(TOKEN, &DEVOUR), (Card::Divination, &MAKE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let old = spawn(&mut game, p, TOKEN, Zone::Battlefield);
    let land = put(&mut game, p, "Island", Zone::Battlefield);
    put(&mut game, p, "Shock", Zone::Graveyard);
    put(&mut game, p, "Swamp", Zone::Library);
    let library = game.state.players[p.index()].library.len() as u64;
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(
        game.observe(p).entry_devour.unwrap().candidates,
        [game.object_ref(land)]
    );
    let root = game.snapshot();
    for sacrifice in [false, true] {
        game.restore(&root).unwrap();
        if sacrifice {
            let object = game.object_ref(land);
            act(&mut game, Action::ChooseEntryDevour { object });
        } else {
            act(&mut game, Action::FinishEntryDevour);
        }
        settle(&mut game);
        let entrant = game
            .state
            .objects
            .iter()
            .enumerate()
            .find(|(index, o)| {
                *index != old as usize && o.card == TOKEN && o.zone == Zone::Battlefield
            })
            .unwrap()
            .0 as CardId;
        assert_eq!(
            game.counter_count(entrant, CounterKind::Book),
            1 + u64::from(sacrifice)
        );
        assert_eq!(game.counter_count(entrant, CounterKind::Study), library);
        assert_eq!(game.counter_count(old, CounterKind::Study), 0);
        assert_eq!(game.object_view(land).zone == Zone::Graveyard, sacrifice);
    }
}

const RETURN: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Graveyard,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    exhaust: false,
    cycling: false,
    once_per_turn: false,
    sorcery: false,
    program: &[Instruction::PutSourceInLibrary {
        origin: Zone::Graveyard,
        position: LibraryPosition::FromTop(3),
    }],
};
const RETURNER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[RETURN],
    ..CardRules::EMPTY
};
const EMPTY_OR_SEVEN: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::HandSizeEither(0, 7),
        program: &[Instruction::draw(1)],
        ..RETURN
    }],
    ..CardRules::EMPTY
};

fn announce(source: CardId) -> Action {
    Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn graveyard_order_clamps_to_short_libraries_and_preserves_new_incarnations() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &RETURNER)]);
    for size in [0, 1, 2, 7] {
        let p = Player::P1;
        let mut game = scenario(p);
        while game.state.players[p.index()].library.len() > size {
            let id = *game.state.players[p.index()].library.last().unwrap();
            game.move_object(id, Zone::Hand);
        }
        let source = put(&mut game, p, "Hill Giant", Zone::Graveyard);
        let original = game.state.players[p.index()].library.clone();
        act(&mut game, announce(source));
        if game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::PayCosts { .. }))
        {
            pay(&mut game);
        }
        let mut stale = game.clone();
        stale.move_object(source, Zone::Exile);
        stale.move_object(source, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.state.players[p.index()].library, original);
        settle(&mut game);
        let mut expected = original;
        expected.insert(size.saturating_sub(2), source);
        assert_eq!(game.state.players[p.index()].library, expected);
    }
}

#[test]
fn exact_hand_size_eligibility_is_locked_when_the_ability_is_announced() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &EMPTY_OR_SEVEN)]);
    for size in [0, 1, 6, 7, 8] {
        let mut game = scenario(Player::P1);
        let p = game.state.active;
        let source = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        for _ in 0..size {
            put(&mut game, p, "Forest", Zone::Hand);
        }
        if size != 0 && size != 7 {
            reject(&mut game, announce(source));
            continue;
        }
        act(&mut game, announce(source));
        if game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::PayCosts { .. }))
        {
            pay(&mut game);
        }
        put(&mut game, p, "Mountain", Zone::Hand);
        let top = *game.state.players[p.index()].library.last().unwrap();
        settle(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Hand);
    }
}
