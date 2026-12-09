//! Paid X and exact sacrifice receipts determine these resolution choices.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BLACK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 1,
        }),
        &[
            Instruction::GrowScaled {
                subject: Subject::Targets,
                amount: AmountValue::ChosenX,
                power: -1,
                toughness: -1,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 5,
                skip: 1,
            },
            Instruction::ChooseGraveyardCreatureReturnTappedAtMost(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const GREEN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 0,
                count: LibrarySelectionCount::DistinctCardTypes(1 | 2),
                filter: LibrarySelectionFilter::Kinds(1 | 2),
                optional: false,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Amount(AmountValue::Sum(&[
                AmountValue::ChosenX,
                AmountValue::Fixed(1),
            ])),
            destination: LibraryPickDestination::HandOrBattlefieldAtAmount {
                value: AmountValue::ChosenX,
                minimum: 5,
            },
            public: true,
            maximum_mana_value: None,
        })],
    ),
    ..BLACK
};
const LOWER_CREATURE: LibrarySelectionFilter = LibrarySelectionFilter::AllOf(&[
    LibrarySelectionFilter::Kinds(1),
    LibrarySelectionFilter::Nonlegendary,
]);
const KETHEK: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MaySacrificeForManaValue {
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 1,
                    nonland: false,
                    other: true,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                skip: 1,
            },
            Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 0,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LOWER_CREATURE,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilMatchBelowManaValue {
                    filter: LOWER_CREATURE,
                    bound: AmountValue::ResolutionSacrificedManaValue,
                },
                destination: LibraryPickDestination::Battlefield,
                public: true,
                maximum_mana_value: None,
            }),
        ],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn cast_x(game: &mut Game, player: Player, value: u32, target: Option<CardId>) {
    let source = spawn(game, player, named("Exsanguinate"), Zone::Hand);
    act(game, Action::AnnounceCast { card: source });
    act(game, Action::ChooseX { value });
    if let Some(card) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn arrange(game: &mut Game, player: Player, names: &[&str]) -> Vec<CardId> {
    let old = game.state.players[player.index()].library.clone();
    for &card in old.iter() {
        game.move_object(card, Zone::Exile);
    }
    names
        .iter()
        .map(|name| put(game, player, name, Zone::Library))
        .collect()
}

#[test]
fn black_twilight_requires_one_owned_qualifying_card_only_at_the_paid_threshold() {
    let _rules = fixture_rules::activate(&[(named("Exsanguinate"), &BLACK)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let target = put(
        &mut game,
        opponent,
        "Ghalta, Primal Hunger",
        Zone::Battlefield,
    );
    let affordable = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let too_large = put(&mut game, player, "Ghalta, Primal Hunger", Zone::Graveyard);
    let foreign = put(&mut game, opponent, "Bear Cub", Zone::Graveyard);

    let mut lower = game.clone();
    cast_x(&mut lower, player, 4, Some(target));
    settle(&mut lower);
    assert_eq!(
        (lower.stats(target).power, lower.stats(target).toughness),
        (8, 8)
    );
    assert_eq!(lower.object_view(affordable).zone, Zone::Graveyard);

    let mut stale = game.clone();
    cast_x(&mut stale, player, 5, Some(target));
    stale.move_object(target, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.object_view(affordable).zone, Zone::Graveyard);

    cast_x(&mut game, player, 5, None);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    passes(&mut game);
    reject(&mut game, Action::DeclineEffectPayment);
    for illegal in [too_large, foreign] {
        let object = game.object_ref(illegal);
        reject(&mut game, Action::SelectGraveyardReturn { object });
    }
    let choose = Action::SelectGraveyardReturn {
        object: game.object_ref(affordable),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose)
        .unwrap();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, choose);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
    settle(&mut game);
    assert_eq!(game.object_view(affordable).zone, Zone::Battlefield);
    assert!(game.object_view(affordable).tapped);
}

#[test]
fn green_twilight_moves_both_types_to_one_chosen_destination() {
    let _rules = fixture_rules::activate(&[(named("Exsanguinate"), &GREEN)]);
    let player = Player::P1;
    for x in [4, 5] {
        let mut game = scenario(player);
        let cards = arrange(
            &mut game,
            player,
            &[
                "Mountain",
                "Opt",
                "Shock",
                "Grizzly Bears",
                "Bear Cub",
                "Forest",
            ],
        );
        let creature = cards[4];
        let land = cards[5];
        cast_x(&mut game, player, x, None);
        passes(&mut game);
        let public = game.observe(player.other()).library_selection.unwrap();
        assert_eq!(public.remaining.len(), x as usize + 1);
        reject(&mut game, Action::FinishLibrarySelection);
        act(&mut game, Action::SelectLibrary { card: creature });
        reject(&mut game, Action::SelectLibrary { card: cards[3] });
        act(&mut game, Action::SelectLibrary { card: land });
        act(&mut game, Action::FinishLibrarySelection);
        if x == 4 {
            settle(&mut game);
            for card in [creature, land] {
                assert_eq!(game.object_view(card).zone, Zone::Hand);
            }
            assert_eq!(game.top_library_card(player), Some(cards[0]));
            continue;
        }
        assert_eq!(
            game.observe(player).library_selection.unwrap().destination,
            "choose_hand_or_battlefield"
        );
        assert_eq!(
            game.observe(player.other())
                .library_selection
                .unwrap()
                .selected
                .len(),
            2
        );
        let saved = game.snapshot();
        for (accept, zone) in [(true, Zone::Battlefield), (false, Zone::Hand)] {
            game.restore(&saved).unwrap();
            act(&mut game, Action::ChooseOptional { accept });
            settle(&mut game);
            for card in [creature, land] {
                assert_eq!(game.object_view(card).zone, zone);
            }
            assert_eq!(game.state.players[player.index()].library.len(), 4);
        }
    }
}

#[test]
fn green_twilight_handles_zero_x_and_a_short_group_without_requiring_two_slots() {
    let _rules = fixture_rules::activate(&[(named("Exsanguinate"), &GREEN)]);
    let player = Player::P0;
    let mut zero = scenario(player);
    let miss = arrange(&mut zero, player, &["Shock"])[0];
    cast_x(&mut zero, player, 0, None);
    passes(&mut zero);
    assert_eq!(
        zero.observe(player.other())
            .library_selection
            .unwrap()
            .remaining
            .len(),
        1
    );
    reject(&mut zero, Action::SelectLibrary { card: miss });
    act(&mut zero, Action::FinishLibrarySelection);
    settle(&mut zero);

    let mut short = scenario(player);
    let land = arrange(&mut short, player, &["Forest"])[0];
    cast_x(&mut short, player, 5, None);
    passes(&mut short);
    act(&mut short, Action::SelectLibrary { card: land });
    act(&mut short, Action::FinishLibrarySelection);
    act(&mut short, Action::ChooseOptional { accept: true });
    settle(&mut short);
    assert_eq!(short.object_view(land).zone, Zone::Battlefield);
}

#[test]
fn kethek_uses_the_sacrificed_creatures_mana_value_even_when_it_is_exiled() {
    let _rules = fixture_rules::activate(&[(named("Bear Cub"), &KETHEK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    put(
        &mut game,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    let sacrifice = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let cards = arrange(
        &mut game,
        player,
        &[
            "Llanowar Elves",
            "Grizzly Bears",
            "Opt",
            "Rona, Herald of Invasion",
            "Hill Giant",
        ],
    );
    game.begin_step(Step::End);
    game.prepare_triggers();
    passes(&mut game);
    let old_source = game.object_ref(source);
    reject(&mut game, Action::Sacrifice { object: old_source });
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert!(decline.observe(player).library_selection.is_none());
    assert_eq!(decline.top_library_card(player), Some(cards[4]));

    let object = game.object_ref(sacrifice);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.object_view(sacrifice).zone, Zone::Exile);
    let look = game.observe(player.other()).library_selection.unwrap();
    assert_eq!(look.remaining.len(), 4);
    assert_eq!(look.candidates, vec![game.object_ref(cards[1])]);
    reject(&mut game, Action::FinishLibrarySelection);
    act(&mut game, Action::SelectLibrary { card: cards[1] });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.object_view(cards[1]).zone, Zone::Battlefield);
    assert_eq!(game.top_library_card(player), Some(cards[0]));
}

#[test]
fn kethek_with_zero_mana_value_reveals_every_card_and_returns_none() {
    let _rules = fixture_rules::activate(&[(named("Bear Cub"), &KETHEK)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    let fish = Card::from_catalogue_id(5317);
    game.create_tokens(player, fish, 1, false);
    let token = game
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.card == fish)
        .unwrap()
        .reference;
    let cards = arrange(
        &mut game,
        player,
        &["Opt", "Llanowar Elves", "Grizzly Bears"],
    );
    game.begin_step(Step::End);
    game.prepare_triggers();
    passes(&mut game);
    act(&mut game, Action::Sacrifice { object: token });
    let look = game.observe(player.other()).library_selection.unwrap();
    assert_eq!(look.remaining.len(), cards.len());
    assert!(look.candidates.is_empty());
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert!(
        cards
            .iter()
            .all(|&card| game.object_view(card).zone == Zone::Library)
    );
}
