//! CR 608.2c applies two selected destroy instructions in printed order.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, object};
use rustmage_core::{cards::*, engine::*};

const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentKeywords {
            kinds: 16,
            other: false,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    }],
    ..CardRules::EMPTY
};
const ARTIFACT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 16,
    relation: -1,
    other: false,
    nonland: true,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const MODAL: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy a creature",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Destroy an artifact",
            targets: TargetPlan::Single(TargetSpec::one(ARTIFACT)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Creature),
                TargetSpec::one(ARTIFACT),
            ]),
            program: &[
                Instruction::Destroy,
                Instruction::SelectGroup(1),
                Instruction::Destroy,
            ],
        },
    ]),
    ..CardRules::EMPTY
};
const REPEATED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[
            Instruction::Destroy,
            Instruction::SelectGroup(1),
            Instruction::Destroy,
        ],
    ),
    ..CardRules::EMPTY
};

const TWILIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: object(16),
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::DestroyTargetsRememberCopies { minimum_x: 5 },
            Instruction::CreateRememberedCopiesThenCleanup {
                keywords: Keywords::HASTE,
                cleanup: temporary_tokens::TokenCleanup::NextEndStepExile { ability: 0 },
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileDelayedBattlefieldObjects],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        targets_up_to_x: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const TREASURE: Card = Card::from_catalogue_id(5302);
const SPIRIT: Card = Card::from_catalogue_id(5326);
const ADD_SPIRIT: ReplacementSpec = ReplacementSpec::AddToken(SPIRIT);
const ADD_TO_TOKEN_BATCH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, ADD_SPIRIT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[ADD_SPIRIT],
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

fn twilight_card() -> Card {
    Card::from_name("Goblin Negotiation").unwrap()
}

fn cast_twilight(game: &mut Game, player: Player, value: u32, targets: &[CardId]) -> CardId {
    let spell = put(game, player, "Goblin Negotiation", Zone::Hand);
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseX { value });
    for &card in targets {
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
    spell
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn one_twilight_copies_exact_destroyed_artifacts_as_one_replacement_event() {
    let _rules = fixture_rules::activate(&[
        (twilight_card(), &TWILIGHT),
        (Card::HillGiant, &ADD_TO_TOKEN_BATCH),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let doubled = put(&mut game, player, "Doubling Season", Zone::Battlefield);
        put(&mut game, player, "Hill Giant", Zone::Battlefield);
        put(&mut game, opponent, "Rest in Peace", Zone::Battlefield);
        let copied = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
        let archive = Card::from_name("Hedron Archive").unwrap();
        let copied_ref = game.object_ref(copied);
        game.apply_temporary_copy(
            copied_ref,
            CopyRecipe::new(archive),
            CopyDeadline::EndOfTurn,
        );
        game.state.objects[copied as usize].gained_keywords = Keywords::TRAMPLE;
        game.add_counter(copied, CounterKind::Charge, 2);
        let shield = put(&mut game, opponent, "Hedron Archive", Zone::Battlefield);
        game.add_counter(shield, CounterKind::Shield, 1);
        let indestructible_land = put(&mut game, opponent, "Scene of the Crime", Zone::Battlefield);
        game.state.objects[indestructible_land as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        let stale = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
        let outsider = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.create_tokens(opponent, TREASURE, 1, false);
        let token = game.controlled_token_ids(opponent).next().unwrap();
        let spell = cast_twilight(
            &mut game,
            player,
            5,
            &[copied, token, shield, indestructible_land, stale],
        );
        let old_stale = game.object_ref(stale);
        game.move_object(stale, Zone::Exile);
        game.move_object(stale, Zone::Battlefield);
        assert_ne!(game.object_ref(stale), old_stale);
        pass_pair(&mut game);

        let replacement = Action::ChooseReplacement {
            source: game.object_ref(doubled),
            ability: 0,
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == replacement)
            .unwrap();
        let revision = game.revision();
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, replacement);
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );

        assert_eq!(game.object_view(copied).zone, Zone::Exile);
        assert_eq!(game.state.objects[token as usize].zone, Zone::Outside);
        assert!(game.on_battlefield(indestructible_land));
        assert!(game.on_battlefield(stale));
        assert!(game.on_battlefield(shield));
        assert_eq!(game.counter_count(shield, CounterKind::Shield), 0);
        let created = game.controlled_token_ids(player).collect::<Vec<_>>();
        let definitions = created
            .iter()
            .map(|&id| game.object_view(id).card)
            .collect::<Vec<_>>();
        assert_eq!(created.len(), 5);
        for (definition, count) in [(archive, 2), (TREASURE, 2), (SPIRIT, 1)] {
            assert_eq!(
                definitions
                    .iter()
                    .filter(|&&found| found == definition)
                    .count(),
                count
            );
        }
        for &token in &created {
            assert!(game.keywords(token).contains(Keywords::HASTE));
            assert!(!game.keywords(token).contains(Keywords::TRAMPLE));
            assert_eq!(game.counter_count(token, CounterKind::Charge), 0);
        }
        let observation = game.observe(player);
        assert!(
            created
                .iter()
                .all(|&id| observation.keyword_effects.iter().any(|effect| {
                    effect.recipient == game.object_ref(id)
                        && effect.keywords.contains(Keywords::HASTE)
                        && effect.expires_turn.is_none()
                }))
        );
        let example = created
            .iter()
            .copied()
            .find(|&id| game.object_view(id).card == archive)
            .unwrap();
        let recipe = game.copiable_recipe(game.object_ref(example));
        game.apply_temporary_copy(game.object_ref(outsider), recipe, CopyDeadline::EndOfTurn);
        assert!(!game.keywords(outsider).contains(Keywords::HASTE));
        game.move_object(spell, Zone::Hand);
        game.begin_step(Step::End);
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        assert!(created.iter().all(|&id| game.on_battlefield(id)));
        settle(&mut game);
        assert!(created.iter().all(|&id| !game.on_battlefield(id)));
        assert!(game.on_battlefield(outsider));
    }
}

#[test]
fn one_twilight_preserves_destroyed_recipe_across_linked_return_entry_choice() {
    let _rules = fixture_rules::activate(&[
        (twilight_card(), &TWILIGHT),
        (Card::GrizzlyBears, &RETURNING_CREATURE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let casket = put(&mut game, opponent, "Glass Casket", Zone::Battlefield);
    let returning = put(&mut game, opponent, "Grizzly Bears", Zone::Exile);
    game.state.exile_links.push(ExileLink {
        source: game.object_ref(casket),
        exiled: game.object_ref(returning),
        return_zone: Zone::Battlefield,
        ability_origin: None,
    });
    cast_twilight(&mut game, player, 5, &[casket]);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    assert_eq!(game.controlled_token_ids(player).count(), 0);
    assert_eq!(game.object_view(casket).zone, Zone::Graveyard);
    let choice = Action::ChooseEntryValue {
        value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
    };
    let saved = game.snapshot();
    let mut restored = scenario(player);
    restored.restore(&saved).unwrap();
    for game in [&mut game, &mut restored] {
        act(game, choice.clone());
        assert!(game.on_battlefield(returning));
        let mut created = game.controlled_token_ids(player);
        let token = created.next().unwrap();
        assert!(created.next().is_none());
        assert_eq!(game.object_view(token).name(), "Glass Casket");
        assert!(game.keywords(token).contains(Keywords::HASTE));
    }
    assert_eq!(game.snapshot(), restored.snapshot());
}

#[test]
fn one_twilight_destroys_below_the_copy_threshold_and_accepts_zero_targets() {
    let _rules = fixture_rules::activate(&[(twilight_card(), &TWILIGHT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let artifact = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    let mut empty = game.clone();
    cast_twilight(&mut empty, player, 5, &[]);
    settle(&mut empty);
    assert!(empty.on_battlefield(artifact));
    assert_eq!(empty.controlled_token_ids(player).count(), 0);
    cast_twilight(&mut game, player, 4, &[artifact]);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.controlled_token_ids(player).count(), 0);
}

#[test]
fn destroying_the_first_target_changes_protection_before_the_second_instruction() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &MODAL),
        (Card::from_name("Grizzly Bears").unwrap(), &PROVIDER),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        let provider = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let artifact = put(
            &mut game,
            player.other(),
            "Basilisk Collar",
            Zone::Battlefield,
        );
        assert!(game.keywords(artifact).contains(Keywords::INDESTRUCTIBLE));
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode: 2 });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(provider),
            },
        );
        let saved = game.snapshot();
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(provider),
            },
        );
        let mut indexed = game.clone();
        let choice = Action::ChooseTarget {
            target: Target::Card(artifact),
        };
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        act(&mut game, choice.clone());
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        assert_eq!(indexed.snapshot(), game.snapshot());
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(provider).zone, Zone::Graveyard);
        assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);

        indexed.restore(&saved).unwrap();
        act(&mut indexed, choice);
        pay(&mut indexed);
        let bounce = put(&mut indexed, player, "Unsummon", Zone::Hand);
        cast(&mut indexed, bounce, Some(Target::Card(provider)));
        settle(&mut indexed);
        assert_eq!(indexed.object_view(provider).zone, Zone::Hand);
        assert_eq!(indexed.object_view(artifact).zone, Zone::Graveyard);
    }
}

#[test]
fn one_legal_object_can_fill_both_distinct_target_groups() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &REPEATED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    let target = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(target, CounterKind::Shield, 1);
    announce(
        &mut game,
        spell,
        &[Target::Card(target), Target::Card(target)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}
