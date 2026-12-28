//! Private non-Saga permanent picks from a library or hand.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LOOK: &[Instruction] = &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
    LibraryLook::Fixed(7),
    LibrarySelectionSpec {
        count: LibrarySelectionCount::Fixed(1),
        filter: LibrarySelectionFilter::AllOf(&[
            LibrarySelectionFilter::Kinds(1 | 2 | 16 | 32 | 64 | 256),
            LibrarySelectionFilter::NonSubtype("Saga"),
        ]),
        optional: true,
        reveal: true,
        remainder: LibraryRemainder::BottomRandom,
    },
))];

const DEPLOY: &[Instruction] = &[Instruction::DeployFilteredHandPermanents {
    maximum: 2,
    filter: SearchFilter::NonSubtype("Saga"),
}];

const PRIVATE_TOP_PICK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Amount(AmountValue::Stat(StatValue::ControllerDomain)),
            destination: LibraryPickDestination::Top,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};

#[test]
fn reordered_top_is_known_to_the_chooser_but_a_random_top_is_not() {
    use rustmage_core::rng::Rng;

    let _rules = fixture_rules::activate(&[(Card::Divination, &PRIVATE_TOP_PICK)]);
    let look = |player, names: &[&str], public| {
        let mut game = scenario(player);
        while let Some(card) = game.top_library_card(player) {
            game.move_object(card, Zone::Graveyard);
        }
        put(&mut game, player, "Mountain", Zone::Battlefield);
        put(&mut game, player, "Forest", Zone::Battlefield);
        let cards: Vec<_> = names
            .iter()
            .map(|name| put(&mut game, player, name, Zone::Library))
            .collect();
        if public {
            game.remember_library_top(player, game.object_ref(*cards.last().unwrap()));
        }
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        game.state.rng = Rng(0);
        (game, cards)
    };

    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let known = |game: &Game, viewer| {
            game.observe(viewer).known_library_top[player.index()].map(|revealed| revealed.object)
        };
        let (mut game, cards) = look(player, &["Shock", "Opt"], true);
        let [lower, old_top] = [game.object_ref(cards[0]), game.object_ref(cards[1])];
        assert_eq!(known(&game, opponent), Some(RevealedLibraryCard::FACE_ONLY));
        assert_eq!(
            game.observe(opponent).known_library_top[player.index()]
                .unwrap()
                .card,
            Card::from_name("Opt").unwrap()
        );
        assert!(game.observe(opponent).library_selection.is_none());
        let fork = game.snapshot();
        for pick in [lower, old_top] {
            game.restore(&fork).unwrap();
            act(&mut game, Action::SelectLibrary { card: pick.card });
            let mut indexed = game.clone();
            let action = Action::FinishLibrarySelection;
            let index = game
                .legal_actions()
                .iter()
                .position(|a| a == &action)
                .unwrap();
            indexed.apply_index(player, game.revision(), index).unwrap();
            act(&mut game, action);
            assert_eq!(game.snapshot(), indexed.snapshot());
            assert_eq!(game.top_library_card(player), Some(pick.card));
            assert_eq!(known(&game, player), Some(pick));
            assert!(known(&game, opponent).is_none());
        }

        game.restore(&fork).unwrap();
        act(&mut game, Action::FinishLibrarySelection);
        assert_eq!(game.top_library_card(player), Some(old_top.card));
        assert!(known(&game, player).is_none());
        assert!(known(&game, opponent).is_none());

        for public in [false, true] {
            let (mut singleton, cards) = look(player, &["Opt"], public);
            let top = singleton.object_ref(cards[0]);
            act(&mut singleton, Action::FinishLibrarySelection);
            assert_eq!(known(&singleton, player), Some(top));
            assert_eq!(
                known(&singleton, opponent),
                public.then_some(RevealedLibraryCard::FACE_ONLY)
            );
        }
    }
}

const SAGA_NAME: &str = "Amok Time";
const SAGA: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: LOOK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: LOOK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: DEPLOY,
        },
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentEntersYou {
            kinds: 1,
            nontoken: false,
            subtype: None,
            include_source: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name(SAGA_NAME).unwrap(), &SAGA),
        (Card::GrizzlyBears, &OBSERVER),
    ])
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn chapter(game: &mut Game, player: Player, number: u16) -> CardId {
    let saga = put(game, player, SAGA_NAME, Zone::Hand);
    cast(game, saga, None);
    pass_pair(game);
    act(
        game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Number(number),
        },
    );
    pass_pair(game);
    saga
}

fn hand_pick(game: &Game, card: CardId) -> Action {
    Action::ChooseHandCard {
        object: Some(game.object_ref(card)),
    }
}

fn drain(game: &mut Game) {
    for _ in 0..24 {
        match game.state.pending {
            Pending::Priority if game.state.stack.is_empty() => {
                assert!(game.state.resolving.is_none());
                return;
            }
            Pending::Priority => act(game, Action::Pass),
            Pending::OrderTriggers { .. } => {
                choose(game, |a| matches!(a, Action::PutTrigger { .. }))
            }
            ref pending => panic!("unexpected deployment choice: {pending:?}"),
        }
    }
    panic!("deployment did not finish");
}

#[test]
fn the_first_two_chapters_reveal_one_eligible_pick_and_bottom_only_the_looked_card_remainder() {
    let _rules = rules();
    for (player, initial_chapter) in [(Player::P0, 1), (Player::P1, 2)] {
        let mut game = scenario(player);
        let base = game.state.players[player.index()].library.clone();
        let [instant, second_saga, creature, land, aura, spell, artifact] = [
            "Opt",
            "The Huntsman's Redemption",
            "Bear Cub",
            "Forest",
            "Pacifism",
            "Shock",
            "Short Bow",
        ]
        .map(|name| put(&mut game, player, name, Zone::Library));
        let cohort = [artifact, spell, aura, land, creature, second_saga, instant];
        chapter(&mut game, player, initial_chapter);
        let library = game.observe(player).library_selection.unwrap();
        assert_eq!(
            library
                .remaining
                .into_iter()
                .map(|object| object.id)
                .collect::<Vec<_>>(),
            cohort
        );
        assert_eq!(library.maximum, 1);
        assert!(library.reveal);
        assert!(!library.public);
        assert!(game.observe(player.other()).library_selection.is_none());
        let unseen_top = base.last().copied().unwrap();
        for card in [instant, second_saga, spell, unseen_top] {
            reject(&mut game, Action::SelectLibrary { card });
        }
        let pick = Action::SelectLibrary { card: land };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &pick)
            .unwrap();
        let mut indexed = game.clone();
        let mut declined = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, pick);
        assert_eq!(game.snapshot(), indexed.snapshot());
        reject(&mut game, Action::SelectLibrary { card: creature });
        assert!(game.observe(player.other()).library_selection.is_none());

        for branch in [&mut game, &mut indexed, &mut declined] {
            act(branch, Action::FinishLibrarySelection);
            drain(branch);
        }
        assert_eq!(game.snapshot(), indexed.snapshot());
        let moved = game.object_ref(land);
        let visible = game.observe(player.other());
        assert!(visible.known_hand.contains(&moved));
        assert!(
            visible
                .objects
                .iter()
                .any(|object| object.reference == moved && object.zone == Zone::Hand)
        );
        assert!(
            cohort
                .into_iter()
                .filter(|&id| id != land)
                .all(|id| !visible.objects.iter().any(|object| object.id == id))
        );
        let library = &game.state.players[player.index()].library;
        assert_eq!(&library[6..], base.as_slice());
        let mut remainder = library[..6].to_vec();
        remainder.sort_unstable();
        assert_eq!(
            remainder,
            [instant, second_saga, creature, aura, spell, artifact]
        );

        let declined_library = &declined.state.players[player.index()].library;
        assert_eq!(&declined_library[7..], base.as_slice());
        let mut all_bottomed = declined_library[..7].to_vec();
        all_bottomed.sort_unstable();
        assert_eq!(
            all_bottomed,
            [instant, second_saga, creature, land, aura, spell, artifact]
        );
        assert!(declined.observe(player.other()).known_hand.is_empty());
    }
}

#[test]
fn the_last_chapter_keeps_selection_private_and_enters_two_permanents_simultaneously() {
    let _rules = rules();
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let foreign = put(&mut game, player.other(), "Forest", Zone::Hand);
        let first = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let second = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let land = put(&mut game, player, "Forest", Zone::Hand);
        let instant = put(&mut game, player, "Opt", Zone::Hand);
        let other_saga = put(&mut game, player, "The Huntsman's Redemption", Zone::Hand);
        let active_saga = chapter(&mut game, player, 3);
        for id in [foreign, instant, other_saga] {
            let forbidden = hand_pick(&game, id);
            reject(&mut game, forbidden);
        }
        let finish = Action::ChooseHandCard { object: None };
        let mut skipped = game.clone();
        act(&mut skipped, finish.clone());
        drain(&mut skipped);
        for id in [first, second, land] {
            assert_eq!(skipped.object_view(id).zone, Zone::Hand);
        }

        let first_pick = hand_pick(&game, first);
        act(&mut game, first_pick.clone());
        reject(&mut game, first_pick);
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        let hidden = game.observe(player.other());
        assert!(hidden.hand_choice.is_none());
        assert!(hidden.actions.is_empty());
        assert_eq!(
            hidden.hand_deployment.unwrap().selected_counts,
            [None, None]
        );
        assert!(!hidden.objects.iter().any(|object| object.id == first));
        assert_eq!(
            game.observe(player).hand_choice.unwrap().selected,
            [game.object_ref(first)]
        );
        let checkpoint = game.snapshot();

        let select_second = hand_pick(&game, second);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &select_second)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, select_second);
        assert_eq!(game.snapshot(), indexed.snapshot());
        drain(&mut game);
        drain(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        for id in [first, second] {
            assert_eq!(game.object_view(id).zone, Zone::Battlefield);
            assert_eq!(game.counter_count(id, CounterKind::PlusOne), 1);
        }
        assert_eq!(game.state.players[player.index()].spells_cast_this_turn, 1);
        assert_eq!(game.object_view(land).zone, Zone::Hand);
        assert_eq!(game.object_view(active_saga).zone, Zone::Graveyard);

        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, finish);
        drain(&mut indexed);
        assert_eq!(indexed.object_view(first).zone, Zone::Battlefield);
        assert_eq!(indexed.object_view(second).zone, Zone::Hand);
        assert_eq!(indexed.counter_count(first, CounterKind::PlusOne), 0);
    }
}

#[test]
fn an_aura_cannot_attach_to_another_selected_entrant() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let aura = put(&mut game, player, "Pacifism", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    chapter(&mut game, player, 3);
    let aura_pick = hand_pick(&game, aura);
    let creature_pick = hand_pick(&game, creature);
    reject(&mut game, aura_pick);
    act(&mut game, creature_pick);
    let finish = Action::ChooseHandCard { object: None };
    if game.legal_actions().contains(&finish) {
        act(&mut game, finish);
    }
    drain(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Hand);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
}
