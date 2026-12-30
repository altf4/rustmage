//! Owned spell-resolution packets for grouped copies and reflexive effects.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const MULTIPLE_TARGET_COPIES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::permanent(0, TargetRelation::Any),
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::TargetsExactlyX,
            Instruction::CreateCopiesOfEachTarget(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const FORK: Instruction = Instruction::CopyTargetSpell {
    group: 0,
    retarget: true,
    exceptions: CopyExceptions::NONE,
};
const CREATURE_COPY: Instruction = Instruction::copy_tokens(Subject::Targets, 1);
const GRAVEYARD_MODES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Copy a spell",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            program: &[FORK],
        },
        SpellMode {
            text: "Copy a creature",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            program: &[CREATURE_COPY],
        },
        SpellMode {
            text: "Both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::SPELL),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[FORK, Instruction::SelectGroup(1), CREATURE_COPY],
        },
    ]),
    extras: &CardExtras {
        spell_cannot_be_copied: true,
        cast_mode_requirements: &[(
            2,
            StatValue::AtLeast {
                value: &StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
                minimum: 8,
            },
        )],
        ..CardExtras::EMPTY
    },
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
const TARGETED_FORK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
        &[FORK],
    ),
    ..CardRules::EMPTY
};

const MIXED_GRAVEYARD_ENTRIES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Each, 10),
            Instruction::ChooseGraveyardReturnFromEach { kinds: 1 | 64 },
            Instruction::AddControlledCreatureTypes(&["Phyrexian"]),
        ],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap_or_else(|| panic!("unknown fixture {name}"))
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn copies(game: &Game, player: Player, name: &str) -> Vec<ObjectView> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter_map(|(id, object)| {
            if object.zone != Zone::Battlefield || object.controller != player {
                return None;
            }
            let view = game.object_view(id as CardId);
            (view.is_token() && view.card == named(name)).then_some(view)
        })
        .collect()
}

fn graveyard_choice(game: &Game, id: CardId) -> Action {
    Action::SelectGraveyardReturn {
        object: game.object_ref(id),
    }
}

fn ready_graveyard_choice(game: &mut Game, player: Player) {
    for _ in 0..16 {
        if game.state.pending == (Pending::EffectChoice { player }) {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("expected the resolving graveyard choice");
}

#[test]
fn mixed_graveyard_entries_are_one_batch_and_each_spell_copy_gets_its_own_choices() {
    let _rules = fixture_rules::activate(&[
        (named("Divination"), &MIXED_GRAVEYARD_ENTRIES),
        (named("Opt"), &TARGETED_FORK),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut g = scenario(player);
    let reserve = put(&mut g, player, "Bear Cub", Zone::Graveyard);
    let existing = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    let token = spawn(&mut g, player, Card::DrakeToken, Zone::Battlefield);
    let enemy = put(&mut g, opponent, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, opponent, "Bear Cub", Zone::Graveyard);
    let walker = put(
        &mut g,
        opponent,
        "Ajani, Caller of the Pride",
        Zone::Graveyard,
    );
    put(&mut g, player, "Forest", Zone::Library);
    let milled = put(&mut g, player, "Shivan Dragon", Zone::Library);
    let stale = graveyard_choice(&g, milled);
    for _ in 0..2 {
        put(&mut g, opponent, "Forest", Zone::Library);
    }
    let spell = put(&mut g, player, "Divination", Zone::Hand);
    let fork = put(&mut g, player, "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    if g.actor() != Some(player) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, fork, Some(Target::Spell(spell)));
    ready_graveyard_choice(&mut g, player);
    assert!(g.state.resolving.as_ref().unwrap().item.is_copy);
    assert!(g.state.players.iter().all(|p| p.library.is_empty()));
    assert_eq!(g.object_view(milled).zone, Zone::Graveyard);
    assert_eq!(g.state.resolving.as_ref().unwrap().milled.len(), 20);
    reject(&mut g, stale);
    reject(&mut g, Action::FinishGraveyardReturn);

    let first = graveyard_choice(&g, milled);
    let actions = g.legal_actions();
    let index = actions.iter().position(|action| action == &first).unwrap();
    let checkpoint = g.snapshot();
    let mut indexed = g.clone();
    indexed.apply_index(player, g.revision(), index).unwrap();
    act(&mut g, first);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
    assert_eq!(g.object_view(milled).zone, Zone::Graveyard);
    let same_owner = graveyard_choice(&g, reserve);
    reject(&mut g, same_owner);
    let walker_choice = graveyard_choice(&g, walker);
    act(&mut g, walker_choice);
    for id in [milled, walker] {
        let card = g.object_view(id);
        assert_eq!(card.zone, Zone::Battlefield);
        assert_eq!(card.controller, player);
    }
    assert_eq!(g.object_view(walker).owner, opponent);
    for id in [existing, token, milled] {
        assert!(g.has_subtype(id, "Phyrexian"));
    }
    assert!(g.has_subtype(existing, "Bear"));
    assert!(!g.has_subtype(walker, "Phyrexian"));
    assert!(!g.has_subtype(enemy, "Phyrexian"));

    ready_graveyard_choice(&mut g, player);
    assert!(!g.state.resolving.as_ref().unwrap().item.is_copy);
    let first = graveyard_choice(&g, second);
    act(&mut g, first);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    let last = graveyard_choice(&g, reserve);
    act(&mut g, last);
    settle(&mut g);
    for id in [second, reserve] {
        assert_eq!(g.object_view(id).controller, player);
        assert!(g.has_subtype(id, "Phyrexian"));
    }
    let late = put(&mut g, player, "Hill Giant", Zone::Battlefield);
    assert!(!g.has_subtype(late, "Phyrexian"));
    let same = g.object_ref(existing);
    g.record_control(same, opponent, None);
    assert!(g.has_subtype(existing, "Phyrexian"));
    g.apply_temporary_copy(
        same,
        CopyRecipe::new(named("Short Bow")),
        CopyDeadline::EndOfTurn,
    );
    assert!(!g.is_creature(existing));
    assert!(!g.has_subtype(existing, "Phyrexian"));
    g.expire_temporary_copies(true);
    assert_eq!(g.object_ref(existing), same);
    assert!(g.has_subtype(existing, "Phyrexian"));
    g.move_object(existing, Zone::Graveyard);
    g.move_object(existing, Zone::Battlefield);
    assert_ne!(g.object_ref(existing), same);
    assert!(!g.has_subtype(existing, "Phyrexian"));
}

#[test]
fn mixed_graveyard_entries_skip_a_graveyard_when_its_mill_was_replaced() {
    let _rules = fixture_rules::activate(&[(named("Divination"), &MIXED_GRAVEYARD_ENTRIES)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut g = scenario(player);
    let replacement = put(&mut g, opponent, "Rest in Peace", Zone::Battlefield);
    let chosen = put(&mut g, player, "Bear Cub", Zone::Graveyard);
    let alternative = put(&mut g, player, "Grizzly Bears", Zone::Graveyard);
    let missed = put(&mut g, opponent, "Hill Giant", Zone::Library);
    let spell = put(&mut g, player, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    ready_graveyard_choice(&mut g, player);
    assert_eq!(g.object_view(missed).zone, Zone::Exile);
    let options = g.observe(player).effect_choice.unwrap();
    assert_eq!(options.required[player.index()], 1);
    assert_eq!(
        options.candidates,
        [g.object_ref(chosen), g.object_ref(alternative)]
    );
    let exact = graveyard_choice(&g, chosen);
    act(&mut g, exact);
    settle(&mut g);
    assert!(g.has_subtype(chosen, "Phyrexian"));
    assert_eq!(g.object_view(alternative).zone, Zone::Graveyard);
    assert_eq!(g.object_view(replacement).zone, Zone::Battlefield);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
}

const PRIVATE_SUBTYPE_REVEAL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::RevealHandSubtypeThenReflexive {
                subtype: "Dragon",
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Any,
                predicate: &TargetPredicate::OtherThanSource,
            })),
            program: &[Instruction::Damage {
                amount: AmountValue::Sum(&[
                    AmountValue::Fixed(2),
                    AmountValue::ReflexiveSubjectCount,
                ]),
                mode: DamageMode::Normal,
            }],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn subtype_hand_reveal_is_private_and_queues_targeted_damage_even_for_zero() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PRIVATE_SUBTYPE_REVEAL)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let dragon = put(&mut game, player, "Firespitter Whelp", Zone::Hand);
        let changeling = put(&mut game, player, "Nameless Inversion", Zone::Hand);
        let unselected = put(&mut game, player, "Shivan Dragon", Zone::Hand);
        let nonmatch = put(&mut game, player, "Opt", Zone::Hand);
        let foreign = put(&mut game, opponent, "Firespitter Whelp", Zone::Hand);
        cast(&mut game, source, None);
        for _ in 0..8 {
            if matches!(game.state.pending, Pending::HandCardChoice { .. }) {
                break;
            }
            act(&mut game, Action::Pass);
        }
        assert_eq!(game.state.pending, Pending::HandCardChoice { player });
        let own = game.observe(player).hand_choice.unwrap();
        assert_eq!(
            own.candidates,
            [dragon, changeling, unselected].map(|id| game.object_ref(id))
        );
        assert!(game.observe(opponent).hand_choice.is_none());
        for id in [nonmatch, foreign] {
            let choice = Action::ChooseHandCard {
                object: Some(game.object_ref(id)),
            };
            reject(&mut game, choice);
        }

        let mut zero = game.clone();
        act(&mut zero, Action::ChooseHandCard { object: None });
        assert_eq!(zero.state.pending, Pending::Targets { player });
        reject(&mut zero, target(source));
        act(
            &mut zero,
            Action::ChooseTarget {
                target: Target::Player(opponent),
            },
        );
        settle(&mut zero);
        assert_eq!(zero.state.players[opponent.index()].life, 18);

        let choose_dragon = Action::ChooseHandCard {
            object: Some(game.object_ref(dragon)),
        };
        let revision = game.revision();
        let before = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &choose_dragon)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, choose_dragon.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&before).unwrap();
        assert_eq!(indexed.snapshot(), before);
        reject(&mut game, choose_dragon);
        let choose_changeling = Action::ChooseHandCard {
            object: Some(game.object_ref(changeling)),
        };
        act(&mut game, choose_changeling);
        assert!(game.observe(opponent).hand_choice.is_none());
        assert!(
            !game
                .observe(opponent)
                .objects
                .iter()
                .any(|row| [dragon, changeling].contains(&row.id))
        );

        act(&mut game, Action::ChooseHandCard { object: None });
        let opponent_view = game.observe(opponent);
        for id in [dragon, changeling] {
            assert!(
                opponent_view
                    .objects
                    .iter()
                    .any(|row| row.id == id && row.zone == Zone::Hand)
            );
        }
        assert!(
            !opponent_view
                .objects
                .iter()
                .any(|row| [unselected, nonmatch].contains(&row.id))
        );
        assert_eq!(game.state.pending, Pending::Targets { player });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(opponent),
            },
        );
        game.move_object(changeling, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, 16);
    }
}

#[test]
fn opponent_graveyard_modes_lock_at_cast_and_the_spell_remains_a_legal_copy_target() {
    let _rules = fixture_rules::activate(&[
        (named("Negate"), &GRAVEYARD_MODES),
        (named("Opt"), &TARGETED_FORK),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Negate", Zone::Hand);
    let original = put(&mut game, p, "Shock", Zone::Hand);
    let creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    cast(&mut game, original, Some(Target::Player(p.other())));
    if game.actor() != Some(p) {
        act(&mut game, Action::Pass);
    }
    for _ in 0..8 {
        put(&mut game, p, "Forest", Zone::Graveyard);
    }
    for _ in 0..7 {
        put(&mut game, p.other(), "Forest", Zone::Graveyard);
    }
    let mut below_threshold = game.clone();
    act(&mut below_threshold, Action::AnnounceCast { card: spell });
    reject(&mut below_threshold, Action::ChooseMode { mode: 2 });
    let eighth = put(&mut game, p.other(), "Forest", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(original),
        },
    );
    act(&mut game, target(creature));
    pay(&mut game);
    let modal = game.state.stack.last().unwrap();
    assert_eq!(modal.mode, Some(2));
    assert_eq!(modal.targets.len(), 2);
    game.move_object(eighth, Zone::Exile);

    if game.actor() != Some(p.other()) {
        act(&mut game, Action::Pass);
    }
    let fork = put(&mut game, p.other(), "Opt", Zone::Hand);
    cast(&mut game, fork, Some(Target::Spell(spell)));
    while game.state.stack.len() == 3 {
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.object_view(fork).zone, Zone::Graveyard);
    assert!(game.state.stack.iter().all(|item| !item.is_copy));
    while matches!(game.state.pending, Pending::Priority) && game.state.stack.len() == 2 {
        act(&mut game, Action::Pass);
    }
    assert!(matches!(game.state.pending, Pending::Retarget { .. }));
    let resolution = game.state.resolving.as_ref().unwrap();
    assert_eq!(
        resolution.item.targets.len(),
        2,
        "resolution pc {} program {:?} targets {:?}",
        resolution.pc,
        resolution.program,
        resolution.item.targets,
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(copies(&game, p, "Bear Cub").len(), 1);
    assert_eq!(game.state.players[p.other().index()].life, 16);
}

#[test]
fn copied_cohort_keeps_noncopiable_haste_when_its_delayed_sacrifice_is_countered() {
    const HASTY_COHORT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[
                Instruction::CreateTargetCopiesWithPermanentKeywordsAndDelayedSacrifice {
                    amount: 5,
                    keywords: Keywords::HASTE,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(named("Opt"), &HASTY_COHORT)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let original = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    let lands = [(); 3].map(|_| put(&mut game, opponent, "Island", Zone::Battlefield));
    cast(&mut game, spell, Some(Target::Card(original)));
    settle(&mut game);

    let cohort = copies(&game, player, "Bear Cub");
    assert_eq!(cohort.len(), 10);
    assert!(!game.keywords(original).contains(Keywords::HASTE));
    for token in &cohort {
        assert!(game.keywords(token.id).contains(Keywords::HASTE));
        let recipe = game.copiable_recipe(token.reference);
        assert!(!recipe.intrinsic_keywords().contains(Keywords::HASTE));
    }

    game.move_object(original, Zone::Exile);
    game.state.step = Step::Main2;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.step, Step::End);
    assert_eq!(game.state.stack.len(), 1);
    let trigger = game.state.stack[0].id;
    let mut sacrificed = game.clone();
    settle(&mut sacrificed);
    assert!(copies(&sacrificed, player, "Bear Cub").is_empty());

    act(&mut game, Action::Pass);
    for land in lands {
        act(&mut game, Action::TapMana { card: land });
    }
    let counter = put(&mut game, opponent, "Tishana's Tidebinder", Zone::Hand);
    cast(&mut game, counter, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Stack(trigger),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    let turn = game.state.turn;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.state.turn > turn);
    for token in cohort {
        assert_eq!(game.object_ref(token.id), token.reference);
        assert!(game.on_battlefield(token.id));
        assert!(game.keywords(token.id).contains(Keywords::HASTE));
    }
}

#[test]
fn each_legal_target_contributes_the_declared_number_to_one_token_batch() {
    let _rules = fixture_rules::activate(&[(named("Divination"), &MULTIPLE_TARGET_COPIES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let doubler = put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 12];
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(&mut game, Action::ChooseX { value: 3 });

        let mut zero = game.clone();
        act(&mut zero, Action::ChooseX { value: 0 });
        pay(&mut zero);
        settle(&mut zero);
        assert!(copies(&zero, player, "Doubling Season").is_empty());
        assert!(copies(&zero, player, "Forest").is_empty());

        let choice = Action::ChooseX { value: 2 };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        let saved = game.snapshot();
        let revision = game.revision();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, choice.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        reject(&mut game, Action::FinishTargets);
        act(&mut game, target(doubler));
        reject(&mut game, target(doubler));
        act(&mut game, target(land));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        assert_eq!(game.mana_payment_domain().unwrap().generic, 8);
        pay(&mut game);
        assert_eq!(game.state.stack.last().unwrap().mana_value(), 9);
        settle(&mut game);
        assert_eq!(copies(&game, player, "Forest").len(), 4);
        assert_eq!(copies(&game, player, "Doubling Season").len(), 4);
    }
}

#[test]
fn partial_target_failure_preserves_x_and_copies_only_the_live_copiable_values() {
    let _rules = fixture_rules::activate(&[(named("Divination"), &MULTIPLE_TARGET_COPIES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let copy = CopyRecipe::new(named("Grizzly Bears"));
    game.apply_temporary_copy(game.object_ref(creature), copy, CopyDeadline::EndOfTurn);
    game.add_counter(creature, CounterKind::PlusOne, 2);
    game.state.objects[creature as usize].tapped = true;
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, target(creature));
    act(&mut game, target(land));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);

    let original_land = game.object_ref(land);
    game.move_object(land, Zone::Hand);
    game.move_object(land, Zone::Battlefield);
    assert_ne!(game.object_ref(land), original_land);
    let mut failed = game.clone();
    failed.move_object(creature, Zone::Hand);
    settle(&mut failed);
    assert!(copies(&failed, player, "Grizzly Bears").is_empty());

    settle(&mut game);
    assert!(copies(&game, player, "Forest").is_empty());
    let tokens = copies(&game, player, "Grizzly Bears");
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert!(!token.tapped);
        assert_eq!(token.counters.get(CounterKind::PlusOne), 0);
        assert_eq!((token.power, token.toughness), (2, 2));
    }
}

const DISCARD_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControllerHandSize),
                minimum: 2,
                skip: 2,
            },
            Instruction::may(1),
            Instruction::DiscardExactlyReflexiveManaValue {
                amount: 2,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::DiscardedCardManaValue,
                players: GroupDamagePlayers::None,
                target_amount: 0,
                exile_if_dies: None,
            },
        }],
    }],
    ..CardRules::EMPTY
};

struct ClearPrevention;

impl Drop for ClearPrevention {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
    }
}

#[test]
fn exact_discards_capture_the_highest_value_for_a_separate_live_creature_sweep() {
    let _rules = fixture_rules::activate(&[(named("Divination"), &DISCARD_DAMAGE)]);
    let _clear = ClearPrevention;
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let peace = put(&mut game, opponent, "Rest in Peace", Zone::Battlefield);
        let own_creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let large_creature = put(
            &mut game,
            opponent,
            "Earthshaker Dreadmaw",
            Zone::Battlefield,
        );
        let opposing_hand = put(&mut game, opponent, "Hill Giant", Zone::Hand);
        let low = put(&mut game, player, "Grizzly Bears", Zone::Library);
        let high = put(&mut game, player, "Hill Giant", Zone::Library);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.hand_count(player), 2);
        assert_eq!(game.object_view(low).zone, Zone::Hand);
        assert_eq!(game.object_view(high).zone, Zone::Hand);
        assert!(matches!(game.state.pending, Pending::EffectOptional { .. }));

        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        assert!(declined.state.stack.is_empty());
        assert_eq!(declined.hand_count(player), 2);
        assert_eq!(declined.object_view(own_creature).damage, 0);

        act(&mut game, Action::ChooseOptional { accept: true });
        act(&mut game, Action::Discard { card: low });
        reject(&mut game, Action::Discard { card: low });
        reject(
            &mut game,
            Action::Discard {
                card: opposing_hand,
            },
        );
        reject(&mut game, Action::ChooseOptional { accept: false });
        assert_eq!(game.object_view(low).zone, Zone::Hand);
        assert!(game.observe(opponent).objects.iter().all(|o| o.id != low));

        let discard = Action::Discard { card: high };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == discard)
            .unwrap();
        let saved = game.snapshot();
        let mut prevented = game.clone();
        {
            let _reset = ClearPrevention;
            zone_replacements::TEST_PREVENT_ZONE_MOVE
                .with(|slot| slot.set(Some(prevented.object_ref(high))));
            act(&mut prevented, discard.clone());
            act(
                &mut prevented,
                Action::ChooseZoneReplacement {
                    effect: ZoneReplacementKind::Prevent,
                },
            );
        }
        assert_eq!(prevented.object_view(high).zone, Zone::Hand);
        assert_eq!(prevented.object_view(low).zone, Zone::Exile);
        assert!(prevented.state.stack.is_empty());
        assert_eq!(prevented.object_view(own_creature).damage, 0);

        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, discard.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, discard);
        assert_eq!(game.snapshot(), indexed.snapshot());

        assert_eq!(game.object_view(low).zone, Zone::Exile);
        assert_eq!(game.object_view(high).zone, Zone::Exile);
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        assert_eq!(
            game.state.players[player.index()].cards_discarded_this_turn,
            2
        );
        let stack = &game.state.stack;
        assert_eq!(stack.len(), 1);
        assert_eq!(stack[0].kind, StackKind::TriggeredAbility { ability: 0 });
        assert_eq!(
            stack[0].event_object.as_ref().unwrap().facts,
            EventObjectFacts::DiscardedManaValue(4)
        );
        assert_eq!(game.object_view(own_creature).damage, 0);

        game.move_object(high, Zone::Hand);
        let later_creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        settle(&mut game);
        assert_eq!(game.object_view(own_creature).zone, Zone::Exile);
        assert_eq!(game.object_view(later_creature).zone, Zone::Exile);
        assert_eq!(game.object_view(large_creature).damage, 4);
        assert_eq!(game.object_view(peace).zone, Zone::Battlefield);
        assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE);
    }
}

#[test]
fn exact_optional_discard_is_unavailable_with_an_insufficient_hand() {
    const DRAW_LOCK: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CantDrawCards],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Divination"), &DISCARD_DAMAGE),
        (named("Short Bow"), &DRAW_LOCK),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    let only = put(&mut game, player, "Hill Giant", Zone::Hand);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 1);
    assert_eq!(game.object_view(only).zone, Zone::Hand);
    assert_eq!(
        game.state.players[player.index()].cards_discarded_this_turn,
        0
    );
}

#[test]
fn live_target_colors_branch_on_current_creature_or_planeswalker_characteristics() {
    const BLUE: u8 = 1 << 1;
    const GREEN: u8 = 1 << 4;
    const DAMAGE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
                1 | PLANESWALKER_KIND,
                TargetRelation::Any,
            ))),
            &[
                Instruction::IfLiveTarget {
                    predicate: LiveTargetPredicate::Colors(BLUE | GREEN),
                    skip: 2,
                },
                Instruction::damage(3),
                Instruction::Skip(1),
                Instruction::damage(1),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(named("Opt"), &DAMAGE)]);
    let player = Player::P0;
    for (name, before, after, damage) in [
        ("Hill Giant", BLUE, 0, 1),
        ("Ajani, Caller of the Pride", 0, GREEN | BLUE, 3),
    ] {
        let mut game = scenario(player);
        let recipient = put(&mut game, player.other(), name, Zone::Battlefield);
        if name != "Hill Giant" {
            game.add_counter(recipient, CounterKind::Loyalty, 6);
        }
        game.set_color_effects(&[recipient], before, AnimationDuration::EndOfTurn);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(recipient)));
        game.set_color_effects(&[recipient], after, AnimationDuration::EndOfTurn);
        settle(&mut game);
        if name == "Hill Giant" {
            assert_eq!(game.object_view(recipient).damage, i128::from(damage));
        } else {
            assert_eq!(
                game.counter_count(recipient, CounterKind::Loyalty),
                6 - damage
            );
        }
    }
}

#[test]
fn live_target_toughness_uses_paid_x_and_rechecks_the_creature_on_resolution() {
    const DESTROY_SMALL_CREATURE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
                CREATURE_KIND | ARTIFACT_KIND,
                TargetRelation::Any,
            ))),
            &[
                Instruction::IfLiveTarget {
                    predicate: LiveTargetPredicate::ToughnessAtMost(AmountValue::ChosenX),
                    skip: 2,
                },
                Instruction::destroy_permanent(Subject::Targets),
                Instruction::Skip(1),
                Instruction::gain_life(1),
            ],
        ),
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(named("Opt"), &DESTROY_SMALL_CREATURE)]);
    let player = Player::P0;
    let opponent = player.other();
    for (name, x, pump, expected_zone) in [
        ("Grizzly Bears", 1, false, Zone::Battlefield),
        ("Grizzly Bears", 2, false, Zone::Graveyard),
        ("Grizzly Bears", 2, true, Zone::Battlefield),
        ("Short Bow", 2, false, Zone::Battlefield),
    ] {
        let mut game = scenario(player);
        let recipient = put(&mut game, opponent, name, Zone::Battlefield);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value: x });
        act(&mut game, target(recipient));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);

        if pump {
            assert_eq!(game.object_view(recipient).toughness, 2);
            act(&mut game, Action::Pass);
            assert_eq!(game.actor(), Some(opponent));
            let growth = put(&mut game, opponent, "Giant Growth", Zone::Hand);
            cast(&mut game, growth, Some(Target::Card(recipient)));
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert_eq!(game.object_view(recipient).toughness, 5);
            assert_eq!(game.state.stack.len(), 1);
        }

        settle(&mut game);
        assert_eq!(
            game.object_view(recipient).zone,
            expected_zone,
            "{name}, X={x}, pump={pump}"
        );
        let expected_life = if expected_zone == Zone::Graveyard {
            STARTING_LIFE
        } else {
            STARTING_LIFE + 1
        };
        assert_eq!(game.state.players[player.index()].life, expected_life);
    }
}

#[test]
fn live_battle_protector_branches_on_the_ability_controller_and_current_protector() {
    const TRACKER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
                BATTLE_KIND,
                TargetRelation::Any,
            ))),
            program: &[
                Instruction::IfLiveTarget {
                    predicate: LiveTargetPredicate::BattleProtectedByOpponent,
                    skip: 2,
                },
                Instruction::RemoveCountersOfKind {
                    subject: Subject::Targets,
                    kind: CounterKind::Defense,
                    amount: AmountValue::Fixed(3),
                },
                Instruction::Skip(1),
                Instruction::put_counters(Subject::Targets, CounterKind::Defense, 2),
            ],
            sorcery: true,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &TRACKER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    let exact = game.object_ref(battle);
    game.add_counter(battle, CounterKind::Defense, 4);
    game.set_battle_protector(exact, opponent);
    choose(&mut game, |action| {
        matches!(action,
        Action::Activate { card, ability: 0, target: Some(Target::Card(id)), .. }
            if *card == source && *id == battle)
            || matches!(action, Action::AnnounceActivate { card, ability: 0, .. } if *card == source)
    });
    if matches!(game.state.pending, Pending::Targets { .. }) {
        act(&mut game, target(battle));
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(source).tapped);
    let mut changed = game.clone();
    settle(&mut game);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 1);

    changed.change_controller(exact, opponent);
    changed.state_based_actions();
    assert_eq!(changed.battle_protector(exact), Some(player));
    changed.move_object(source, Zone::Graveyard);
    settle(&mut changed);
    assert_eq!(changed.counter_count(battle, CounterKind::Defense), 6);
}

#[test]
fn an_enters_trigger_can_destroy_one_legendary_group_or_both_in_order() {
    const LEGENDARY: Instruction = Instruction::DestroyCreaturesByLegendaryStatus(true);
    const NONLEGENDARY: Instruction = Instruction::DestroyCreaturesByLegendaryStatus(false);
    const ENTRANT: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::modal(&[
                SpellMode {
                    text: "Legendary group",
                    targets: TargetPlan::NONE,
                    program: &[LEGENDARY],
                },
                SpellMode {
                    text: "Nonlegendary group",
                    targets: TargetPlan::NONE,
                    program: &[NONLEGENDARY],
                },
                SpellMode {
                    text: "Both groups",
                    targets: TargetPlan::NONE,
                    program: &[LEGENDARY, NONLEGENDARY],
                },
            ])],
        }],
        ..CardRules::EMPTY
    };
    const PROTECTOR: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::OTHER_YOURS,
                Keywords::INDESTRUCTIBLE,
            ))],
        }],
        ..CardRules::EMPTY
    };
    let legend_name = "Tolsimir, Midnight's Light";
    let _scope = fixture_rules::activate(&[
        (named("Impact Tremors"), &ENTRANT),
        (named(legend_name), &PROTECTOR),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let legend = put(&mut game, player, legend_name, Zone::Battlefield);
    let protected = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let unprotected = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(protected).contains(Keywords::INDESTRUCTIBLE));
    let entrant = put(&mut game, player, "Impact Tremors", Zone::Hand);
    cast(&mut game, entrant, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let modes: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseMode { mode } => Some(mode),
            _ => None,
        })
        .collect();
    assert_eq!(modes, [0, 1, 2]);
    for (mode, destroyed) in [
        (0, [true, false, false]),
        (1, [false, false, true]),
        (2, [true, true, true]),
    ] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseMode { mode });
        settle(&mut branch);
        assert_eq!(
            [legend, protected, unprotected]
                .map(|id| branch.object_view(id).zone == Zone::Graveyard),
            destroyed
        );
        assert_eq!(branch.object_view(entrant).zone, Zone::Battlefield);
    }
}

#[test]
fn private_hand_bottom_counts_actual_moves_before_the_draw() {
    use rustmage_core::engine::zone_replacements;

    const CYCLE_HAND: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::BottomHandRememberCount,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(0),
                    optional_skip: None,
                },
                Instruction::Draw(
                    PlayerSet::Controller,
                    AmountValue::Sum(&[AmountValue::MovedCount, AmountValue::Fixed(1)]),
                ),
            ],
        ),
        ..CardRules::EMPTY
    };

    struct ResetPrevention;
    impl Drop for ResetPrevention {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
        }
    }

    let _rules = fixture_rules::activate(&[(named("Opt"), &CYCLE_HAND)]);
    for player in [Player::P0, Player::P1] {
        let _reset = ResetPrevention;
        let mut game = scenario(player);
        let opponent = player.other();
        let foreign = put(&mut game, opponent, "Negate", Zone::Hand);
        let first_bottom = put(&mut game, player, "Disenchant", Zone::Hand);
        let second_bottom = put(&mut game, player, "Shock", Zone::Hand);
        let prevented = put(&mut game, player, "Negate", Zone::Hand);
        let retained = put(&mut game, player, "Savannah Lions", Zone::Hand);
        let top = [0; 4].map(|_| put(&mut game, player, "Forest", Zone::Library));
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.observe(player).effect_choice.is_some());
        assert!(game.observe(opponent).effect_choice.is_none());
        assert!(game.observe(opponent).actions.is_empty());

        let mut zero = game.clone();
        act(&mut zero, Action::FinishEffectChoice);
        assert_eq!(zero.state.players[player.index()].cards_drawn_this_turn, 1);
        assert_eq!(zero.object_view(top[3]).zone, Zone::Hand);
        assert_eq!(zero.object_view(top[2]).zone, Zone::Library);
        assert_eq!(zero.object_view(first_bottom).zone, Zone::Hand);

        let foreign = game.object_ref(foreign);
        reject(&mut game, Action::BottomHandCard { object: foreign });
        for card in [first_bottom, prevented, second_bottom] {
            let object = game.object_ref(card);
            act(&mut game, Action::BottomHandCard { object });
            reject(&mut game, Action::BottomHandCard { object });
            assert_eq!(game.object_view(card).zone, Zone::Hand);
            assert!(game.observe(opponent).effect_choice.is_none());
        }

        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| {
            rule.set(Some(game.object_ref(prevented)));
        });
        let saved = game.snapshot();
        let revision = game.revision();
        let finish = Action::FinishEffectChoice;
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &finish)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, finish.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
        assert_eq!(
            game.state.players[player.index()].library[..2],
            [first_bottom, second_bottom],
        );
        assert_eq!(game.object_view(prevented).zone, Zone::Hand);
        assert_eq!(game.object_view(retained).zone, Zone::Hand);
        assert_eq!(game.object_view(top[0]).zone, Zone::Library);
        for card in top.into_iter().skip(1) {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
        }
        indexed.restore(&saved).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        act(&mut indexed, finish);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}
