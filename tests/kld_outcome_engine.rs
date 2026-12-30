//! Exact destruction results and live hand-size settings.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const DESTRUCTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::DestroyTargetGainLifeIfDestroyed],
    ),
    ..CardRules::EMPTY
};

const HAND_SIZE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaximumHandSizeBySourceCounters(
            CounterKind::Hour,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn destruction_counts_only_a_successful_move_and_accepts_exile_replacement() {
    let shock = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(shock, &DESTRUCTION)]);
    let player = Player::P0;
    for (indestructible, replacement, destination) in [
        (true, false, Zone::Battlefield),
        (false, false, Zone::Graveyard),
        (false, true, Zone::Exile),
    ] {
        let mut game = scenario(player);
        let victim = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        game.add_counter(victim, CounterKind::PlusOne, 2);
        if indestructible {
            game.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        if replacement {
            put(&mut game, player, "Rest in Peace", Zone::Battlefield);
        }
        let spell = spawn(&mut game, player, shock, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(victim)));
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, destination);
        assert_eq!(
            game.state.players[player.index()].life,
            if indestructible { 20 } else { 25 }
        );
    }
}

#[test]
fn current_hour_counters_use_their_original_hand_size_timestamp() {
    let source = Card::from_name("Fountain of Renewal").unwrap();
    let _rules = fixture_rules::activate(&[(source, &HAND_SIZE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let permanent = spawn(&mut game, player, source, Zone::Battlefield);
    let counts = |game: &Game| game.observe(player).hand_size_timeline.unwrap().maximum;
    game.add_counter(permanent, CounterKind::Hour, 5);
    assert_eq!(counts(&game), [Some(5), Some(7)]);
    let newer = put(&mut game, player, "Reliquary Tower", Zone::Battlefield);
    game.add_counter(permanent, CounterKind::Hour, 1);
    assert_eq!(counts(&game), [None, Some(7)]);
    game.move_object(newer, Zone::Graveyard);
    assert_eq!(counts(&game), [Some(6), Some(7)]);
    let before = game.snapshot();
    game.restore(&before).unwrap();
    assert_eq!(counts(&game), [Some(6), Some(7)]);
}

const NAMED_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
        &[
            Instruction::ChooseNonartifactNonlandCardName,
            Instruction::ExileAnyNumberTargetNamedCardsAndReplaceHand,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn named_search_rejects_artifacts_and_lands_and_counts_each_actual_hand_exile() {
    let spell = Card::Divination;
    let _rules = fixture_rules::activate(&[(spell, &NAMED_SEARCH)]);
    let searcher = Player::P0;
    let owner = searcher.other();
    let mut game = scenario(searcher);
    let first = put(&mut game, owner, "Bear Cub", Zone::Hand);
    let second = put(&mut game, owner, "Bear Cub", Zone::Hand);
    let left = put(&mut game, owner, "Bear Cub", Zone::Graveyard);
    let library = put(&mut game, owner, "Bear Cub", Zone::Library);
    let source = spawn(&mut game, searcher, spell, Zone::Hand);
    cast(&mut game, source, Some(Target::Player(owner)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let name = |name| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(rustmage::CardName::from_name(name).unwrap()),
    };
    reject(&mut game, name("Forest"));
    reject(&mut game, name("Ornithopter"));
    assert!(game.legal_actions().contains(&name("Ancestral Recall")));
    act(&mut game, name("Bear Cub"));
    assert!(game.observe(owner).effect_choice.is_none());
    let before = game.snapshot();
    for card in [first, second, library] {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    choose(&mut game, |action| matches!(action, Action::FinishSearch));
    for card in [first, second, library] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(left).zone, Zone::Graveyard);
    assert_eq!(game.state.players[owner.index()].library.len(), 6);
    game.restore(&before).unwrap();
    assert_eq!(game.snapshot(), before);
}

const MILL_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        &[
            Instruction::may_for(PlayerSet::Targeted, 2),
            Instruction::draw(3),
            Instruction::Skip(1),
            Instruction::MillControllerAndDamageTargetPlayerByManaValue(3),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn declined_draw_uses_the_mana_values_of_only_the_actual_public_mill() {
    let spell = Card::Divination;
    let _rules = fixture_rules::activate(&[(spell, &MILL_DAMAGE)]);
    let player = Player::P0;
    for exiles_instead in [false, true] {
        let mut game = scenario(player);
        if exiles_instead {
            put(
                &mut game,
                player.other(),
                "Rest in Peace",
                Zone::Battlefield,
            );
        }
        let hill = put(&mut game, player, "Hill Giant", Zone::Library);
        let opt = put(&mut game, player, "Opt", Zone::Library);
        let forest = put(&mut game, player, "Forest", Zone::Library);
        let source = spawn(&mut game, player, spell, Zone::Hand);
        cast(&mut game, source, Some(Target::Player(player.other())));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(player.other()));
        let before = game.snapshot();
        let mut drawn = game.clone();
        act(&mut drawn, Action::ChooseOptional { accept: true });
        assert_eq!(drawn.state.players[player.other().index()].life, 20);
        for object in [hill, opt, forest] {
            assert_eq!(drawn.object_view(object).zone, Zone::Hand);
        }
        act(&mut game, Action::ChooseOptional { accept: false });
        assert_eq!(game.state.players[player.other().index()].life, 15);
        for object in [hill, opt, forest] {
            let destination = if exiles_instead {
                Zone::Exile
            } else {
                Zone::Graveyard
            };
            assert_eq!(game.object_view(object).zone, destination);
        }
        game.restore(&before).unwrap();
        assert_eq!(game.snapshot(), before);
    }
}

#[test]
fn a_self_targeted_named_search_checks_library_prohibitions_once_per_menu() {
    const EXTRA_LAND: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AdditionalLandPlays(1)],
        }],
        ..CardRules::EMPTY
    };
    let spell = Card::Divination;
    let provider = Card::from_name("Fountain of Renewal").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &NAMED_SEARCH), (provider, &EXTRA_LAND)]);
    let measure = |width| {
        let player = Player::P0;
        let mut game = scenario(player);
        for _ in 0..width {
            spawn(&mut game, player.other(), provider, Zone::Battlefield);
            spawn(&mut game, player, Card::Forest, Zone::Library);
        }
        let source = spawn(&mut game, player, spell, Zone::Hand);
        cast(&mut game, source, Some(Target::Player(player)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(
            &mut game,
            Action::ChooseEntryValue {
                value: EntryChoiceValue::CardName(
                    rustmage::CardName::from_name("Bear Cub").unwrap(),
                ),
            },
        );
        Game::take_relation_reads();
        assert_eq!(
            game.legal_actions(),
            [Action::Concede, Action::FinishSearch]
        );
        Game::take_relation_reads()
    };
    let narrow = measure(8);
    let wide = measure(32);
    assert!(narrow >= 8);
    assert!(
        wide <= narrow * 4 + 32,
        "search relation reads grew from {narrow} to {wide}"
    );
}

#[test]
fn indestructible_is_a_legal_trigger_target_but_an_impossible_optional_destruction() {
    const OPTIONAL: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OTHER_CREATURE)),
            program: &[
                Instruction::may(1),
                Instruction::DestroyTargetGainLifeIfDestroyed,
            ],
        }],
        ..CardRules::EMPTY
    };
    let source = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(source, &OPTIONAL)]);
    let controller = Player::P0;
    let mut game = scenario(controller);
    let victim = put(
        &mut game,
        controller.other(),
        "Hill Giant",
        Zone::Battlefield,
    );
    game.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let creature = spawn(&mut game, controller, source, Zone::Hand);
    cast(&mut game, creature, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(game.state.players[controller.index()].life, 20);
}
