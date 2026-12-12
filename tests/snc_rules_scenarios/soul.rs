//! Legal targets yield simultaneous compensation regardless of destruction outcome.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ANGEL: Card = Card::from_catalogue_id(5313);
const CAT: Card = Card::from_catalogue_id(5252);
const SOUL: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            min: 0,
            max: 3,
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: true,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
        }),
        program: &[
            Instruction::DestroyTargetsRememberControllers,
            Instruction::CreateTokensForRememberedControllers(ANGEL),
        ],
    }],
    ..CardRules::EMPTY
};
const SUBSTITUTE: ReplacementSpec = ReplacementSpec::MayReplaceTokensWithOneOf(&[CAT]);
const SUBSTITUTE_TOKENS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, SUBSTITUTE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[SUBSTITUTE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const RETURNING_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn enter_source(game: &mut Game, player: Player) -> CardId {
    let source = put(game, player, "Grizzly Bears", Zone::Hand);
    cast(game, source, None);
    pass_pair(game);
    source
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn targets(game: &mut Game, cards: &[CardId]) {
    for &card in cards {
        act(game, target(card));
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn recipes(game: &Game, player: Player) -> Vec<Card> {
    game.controlled_token_ids(player)
        .map(|id| game.object_view(id).card)
        .collect()
}

#[test]
fn saved_controller_is_the_current_one_and_illegal_targets_give_no_tokens() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOUL)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let shielded = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let indestructible = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let departed = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        game.add_counter(shielded, CounterKind::Shield, 1);
        game.state.objects[indestructible as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        let source = enter_source(&mut game, player);
        reject(&mut game, target(land));
        reject(&mut game, target(source));

        let mut declined = game.clone();
        targets(&mut declined, &[]);
        settle(&mut declined);
        assert!(recipes(&declined, player).is_empty());

        targets(&mut game, &[shielded, indestructible, departed]);
        game.change_controller(game.object_ref(shielded), player.other());
        let mut redirected = game.clone();
        put(&mut redirected, player, "Rest in Peace", Zone::Battlefield);
        settle(&mut redirected);
        assert_eq!(redirected.object_view(departed).zone, Zone::Exile);
        assert_eq!(recipes(&redirected, player.other()), [ANGEL, ANGEL]);

        game.move_object(departed, Zone::Exile);
        settle(&mut game);
        for card in [shielded, indestructible] {
            assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        }
        assert_eq!(game.counter_count(shielded, CounterKind::Shield), 0);
        assert_eq!(recipes(&game, player), [ANGEL]);
        assert_eq!(recipes(&game, player.other()), [ANGEL]);
    }
}

#[test]
fn each_affected_player_applies_token_replacements_to_their_whole_group() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SOUL),
        (Card::HillGiant, &SUBSTITUTE_TOKENS),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    for controller in [player, player.other()] {
        put(&mut game, controller, "Hill Giant", Zone::Battlefield);
    }
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let third = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let source = enter_source(&mut game, player);
    assert!(game.on_battlefield(source));
    targets(&mut game, &[first, second, third]);
    pass_pair(&mut game);
    for card in [first, second, third] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(game.actor(), Some(player));
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let replace = Action::ChooseToken { token: CAT };
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| *action == replace)
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, replace);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.actor(), Some(player.other()));
    assert!(recipes(&game, player).is_empty());
    assert!(recipes(&game, player.other()).is_empty());
    act(&mut game, Action::ChooseOptional { accept: false });
    settle(&mut game);
    assert_eq!(recipes(&game, player), [CAT, CAT]);
    assert_eq!(recipes(&game, player.other()), [ANGEL]);
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.actor(), Some(player));
    assert!(recipes(&indexed, player).is_empty());
}

#[test]
fn linked_return_entry_choice_happens_before_compensation_creation() {
    let returning_definition = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SOUL),
        (returning_definition, &RETURNING_CREATURE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let casket = put(&mut game, opponent, "Glass Casket", Zone::Battlefield);
    let returning = put(&mut game, opponent, "Bear Cub", Zone::Exile);
    game.state.exile_links.push(ExileLink {
        source: game.object_ref(casket),
        exiled: game.object_ref(returning),
        return_zone: Zone::Battlefield,
        ability_origin: None,
    });
    enter_source(&mut game, player);
    targets(&mut game, &[casket]);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    assert_eq!(game.object_view(casket).zone, Zone::Graveyard);
    assert!(recipes(&game, opponent).is_empty());
    let saved = game.snapshot();
    let mut restored = scenario(player);
    restored.restore(&saved).unwrap();
    let choice = Action::ChooseEntryValue {
        value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
    };
    for branch in [&mut game, &mut restored] {
        act(branch, choice.clone());
        settle(branch);
        assert!(branch.on_battlefield(returning));
        assert_eq!(recipes(branch, opponent), [ANGEL]);
    }
    assert_eq!(game.snapshot(), restored.snapshot());
}
