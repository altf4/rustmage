//! Exact token creation cohorts and actual land arrivals across replacement choices.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const TOKEN: Card = Card::from_catalogue_id(5317);
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
            Instruction::CreateTokensScaledRememberEntrants {
                token: TOKEN,
                amount: AmountValue::ChosenX,
                tapped: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 5,
                skip: 1,
            },
            Instruction::DestroyCreaturesExceptRemembered,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DOUBLING: ReplacementSpec = ReplacementSpec::DoubleTokens { effects_only: true };
const DOUBLER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLING)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLING],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const EXPAND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibraryToRememberEntryCount {
                effect: LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        look: 6,
                        count: LibrarySelectionCount::Fixed(2),
                        filter: LibrarySelectionFilter::Kinds(2),
                        optional: true,
                        reveal: false,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::Fixed(6),
                    destination: LibraryPickDestination::BattlefieldTapped,
                    public: false,
                    maximum_mana_value: None,
                },
                kinds: 2,
            },
            Instruction::Proliferate(AmountValue::MovedCountShortfall(2)),
        ],
    ),
    ..CardRules::EMPTY
};
const COPY_LAND: CardRules = CardRules {
    effect: Effect::Land,
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn sweep_spares_only_this_creation_cohort_after_doubling_and_honors_x_threshold() {
    let spell = named("Exsanguinate");
    let doubler = named("Candy Trail");
    let _rules = fixture_rules::activate(&[(spell, &SWEEP), (doubler, &DOUBLER)]);
    let player = Player::P0;
    for x in [4, 5] {
        let mut game = scenario(player);
        game.create_tokens(player, TOKEN, 1, false);
        let old = game
            .observe(player)
            .objects
            .into_iter()
            .find(|o| o.card == TOKEN)
            .unwrap()
            .reference;
        spawn(&mut game, player, doubler, Zone::Battlefield);
        let other = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let immune = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.grant_keyword_effects(&[immune], game.object_ref(immune), Keywords::INDESTRUCTIBLE);

        let source = spawn(&mut game, player, spell, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: source });
        act(&mut game, Action::ChooseX { value: x });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 20 + i128::from(x));
        assert_eq!(game.object_view(old.card).zone == Zone::Battlefield, x == 4);
        assert_eq!(game.object_view(other).zone == Zone::Battlefield, x == 4);
        assert_eq!(game.object_view(immune).zone, Zone::Battlefield);
        let token_count = game
            .observe(player)
            .objects
            .into_iter()
            .filter(|o| o.card == TOKEN && o.zone == Zone::Battlefield)
            .count();
        assert_eq!(token_count, 2 * x as usize + usize::from(x == 4));
    }
}

fn look_at_six(game: &mut Game, player: Player, top_land: &str) -> (CardId, [CardId; 6]) {
    let underneath = game.top_library_card(player).unwrap();
    let cards = [
        "Shock",
        "Llanowar Elves",
        "Grizzly Bears",
        "Opt",
        "Plains",
        top_land,
    ]
    .map(|name| put(game, player, name, Zone::Library));
    let source = put(game, player, "Divination", Zone::Hand);
    cast(game, source, None);
    passes(game);
    let selection = game.observe(player).library_selection.unwrap();
    assert_eq!(selection.remaining.len(), 6);
    assert!(game.observe(player.other()).library_selection.is_none());
    (underneath, cards)
}

#[test]
fn zero_one_or_two_actual_lands_determine_independent_proliferation_choices() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &EXPAND)]);
    let player = Player::P1;
    let opponent = player.other();
    for count in 0..=2 {
        let mut game = scenario(player);
        let permanent = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.add_counter(permanent, CounterKind::PlusOne, 1);
        let reference = game.object_ref(permanent);
        game.state.players[opponent.index()].poison_counters = 1;
        let (underneath, cards) = look_at_six(&mut game, player, "Island");
        reject(&mut game, Action::SelectLibrary { card: cards[0] });
        for &card in &cards[4..4 + count] {
            act(&mut game, Action::SelectLibrary { card });
        }
        act(&mut game, Action::FinishLibrarySelection);
        assert_eq!(game.top_library_card(player), Some(underneath));
        let bottom = game.state.players[player.index()].library[..6 - count]
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            bottom,
            cards
                .iter()
                .filter(|&&card| !cards[4..4 + count].contains(&card))
                .copied()
                .collect()
        );
        for &card in &cards[4..4 + count] {
            let object = game.object_view(card);
            assert_eq!(object.zone, Zone::Battlefield);
            assert!(object.tapped);
        }
        let events = 2 - count;
        assert_eq!(
            game.observe(player)
                .proliferate_choice
                .map_or(0, |view| view.remaining),
            events as u128
        );
        if events >= 1 {
            act(
                &mut game,
                Action::ProliferatePermanent { object: reference },
            );
            act(&mut game, Action::FinishProliferate);
        }
        if events == 2 {
            assert!(
                game.observe(player)
                    .proliferate_choice
                    .unwrap()
                    .selected_permanents
                    .is_empty()
            );
            act(&mut game, Action::ProliferatePlayer { player: opponent });
            act(&mut game, Action::FinishProliferate);
        }
        settle(&mut game);
        assert_eq!(
            game.counter_count(permanent, CounterKind::PlusOne),
            1 + u64::from(events >= 1)
        );
        assert_eq!(
            game.state.players[opponent.index()].poison_counters,
            1 + u64::from(events == 2)
        );
    }
}

#[test]
fn selected_land_that_enters_as_a_creature_does_not_fill_a_land_slot() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &EXPAND), (Card::Forest, &COPY_LAND)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let reference = game.object_ref(bear);
    let (underneath, cards) = look_at_six(&mut game, player, "Forest");
    let forest = cards[5];
    act(&mut game, Action::SelectLibrary { card: cards[4] });
    act(&mut game, Action::SelectLibrary { card: forest });
    act(&mut game, Action::FinishLibrarySelection);
    let choice = Action::ChooseEntryCopy {
        object: Some(reference),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choice)
        .unwrap();
    let snapshot = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, choice);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.object_view(forest).zone, Zone::Battlefield);
    assert_eq!(game.object_view(forest).kinds & (1 | 2), 1);
    assert!(game.object_view(forest).tapped);
    assert_eq!(game.top_library_card(player), Some(underneath));
    assert_eq!(
        game.observe(player).proliferate_choice.unwrap().remaining,
        1
    );
    act(&mut game, Action::FinishProliferate);
    settle(&mut game);

    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, Action::ChooseEntryCopy { object: None });
    settle(&mut indexed);
    assert!(indexed.object_view(forest).kinds & 2 != 0);
    assert!(indexed.observe(player).proliferate_choice.is_none());
}
