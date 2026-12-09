use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::{cards::*, engine::*};

const GRANT: Keywords = Keywords::TRAMPLE.union(Keywords::LIFELINK);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::OwnTurnSourceAndKindCreatureWard {
        kinds: 32,
        keywords: GRANT,
        ward: 0,
    }],
}];
const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::Ward),
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                colored: [0; 6],
                generic: 2,
            },
            subject: CounterSubject::Related,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};

fn fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &SOURCE),
        (Card::from_name("Summon: Fat Chocobo").unwrap(), &SOURCE),
    ])
}
fn target_from_opponent(game: &mut Game, target: CardId) -> CardId {
    let opponent = Player::P1;
    let spell = put(game, opponent, "Unsummon", Zone::Hand);
    if game.actor() != Some(opponent) {
        act(game, Action::Pass);
    }
    cast(game, spell, Some(Target::Card(target)));
    spell
}

#[test]
fn ward_and_keywords_use_one_source_or_enchantment_creature_recipient_set() {
    let _rules = fixture();
    let player = Player::P0;
    for provider_name in ["Grizzly Bears", "Summon: Fat Chocobo"] {
        let mut game = scenario(player);
        let provider = put(&mut game, player, provider_name, Zone::Battlefield);
        let enchantment = put(
            &mut game,
            player,
            "Summon: Primal Garuda",
            Zone::Battlefield,
        );
        let enemy = put(
            &mut game,
            player.other(),
            "Summon: Primal Garuda",
            Zone::Battlefield,
        );
        let vanilla = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let noncreature = put(&mut game, player, "Spelunking", Zone::Battlefield);
        for id in [provider, enchantment] {
            assert!(game.keywords(id).contains(GRANT));
        }
        for id in [enemy, vanilla, noncreature] {
            assert!(!game.keywords(id).intersects(GRANT));
        }

        for target in [provider, enchantment, vanilla] {
            let mut branch = game.clone();
            let spell = target_from_opponent(&mut branch, target);
            if target == vanilla {
                assert_eq!(branch.state.stack.len(), 1);
                continue;
            }
            assert_eq!(branch.state.stack.len(), 2);
            let ward = branch.state.stack.last().unwrap();
            assert_eq!(ward.source.unwrap().object, branch.object_ref(target));
            assert_eq!(
                ward.attachment_trigger.as_ref().unwrap().grantor,
                branch.object_ref(provider)
            );
            if target == enchantment {
                branch.move_object(provider, Zone::Exile);
                assert!(!branch.keywords(enchantment).intersects(GRANT));
                act(&mut branch, Action::Pass);
                act(&mut branch, Action::Pass);
                act(&mut branch, Action::DeclineResolutionMana);
                assert_eq!(branch.object_view(spell).zone, Zone::Graveyard);
                assert_eq!(branch.object_view(target).zone, Zone::Battlefield);
            }
        }
    }
}

#[test]
fn each_provider_grants_a_separate_ward_and_later_ability_removal_suppresses_one() {
    let _rules = fixture();
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Summon: Fat Chocobo", Zone::Battlefield);
    let target = put(
        &mut game,
        player,
        "Summon: Primal Garuda",
        Zone::Battlefield,
    );
    let mut two = game.clone();
    target_from_opponent(&mut two, target);
    assert_eq!(two.state.ordering_triggers.len(), 2);
    let mut grantors: Vec<_> = two
        .state
        .ordering_triggers
        .iter()
        .map(|ward| ward.attachment_trigger.as_ref().unwrap().grantor)
        .collect();
    grantors.sort_unstable();
    assert_eq!(grantors, [two.object_ref(first), two.object_ref(second)]);

    let blank = put(&mut game, player, "Witness Protection", Zone::Hand);
    cast(&mut game, blank, Some(Target::Card(first)));
    settle(&mut game);
    assert!(!game.keywords(first).intersects(GRANT));
    assert!(game.keywords(target).contains(GRANT));
    target_from_opponent(&mut game, target);
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(
        game.state.stack[1]
            .attachment_trigger
            .as_ref()
            .unwrap()
            .grantor,
        game.object_ref(second)
    );
}

#[test]
fn the_grants_disappear_on_the_opponents_turn() {
    let _rules = fixture();
    let player = Player::P0;
    let mut game = scenario(player.other());
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let target = put(
        &mut game,
        player,
        "Summon: Primal Garuda",
        Zone::Battlefield,
    );
    for id in [source, target] {
        assert!(!game.keywords(id).intersects(GRANT));
    }
    target_from_opponent(&mut game, target);
    assert_eq!(game.state.stack.len(), 1);
}

const FILTERED_GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentWard {
            filter: ControlledPermanentFilter {
                subtype: Some("Goblin"),
                ..ControlledPermanentFilter::ANY
            },
            other: true,
            ability: 0,
        }],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentWard {
            filter: ControlledPermanentFilter {
                legendary: true,
                ..ControlledPermanentFilter::ANY
            },
            other: false,
            ability: 0,
        }],
    },
];
const FILTERED_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: FILTERED_GROUPS,
    extras: &CardExtras {
        static_ability_groups: FILTERED_GROUPS,
        ..CardExtras::EMPTY
    },
    triggers: SOURCE.triggers,
    ..CardRules::EMPTY
};
const BOUNCE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};

#[test]
fn filtered_ward_qualifies_legendary_lands_and_other_kindred_permanents() {
    let carrier = Card::from_name("Boggart Cursecrafter").unwrap();
    let _rules = fixture_rules::activate(&[
        (carrier, &FILTERED_PROVIDER),
        (Card::from_name("Opt").unwrap(), &BOUNCE),
    ]);
    let defender = Player::P1;
    let attacker = defender.other();
    let mut base = scenario(attacker);
    let source = spawn(&mut base, defender, carrier, Zone::Battlefield);
    let kindred = put(&mut base, defender, "Boggart Mischief", Zone::Battlefield);
    assert!(!base.is_creature(kindred));
    let legendary = put(&mut base, defender, "Three Tree City", Zone::Battlefield);
    let ordinary = put(&mut base, defender, "Forest", Zone::Battlefield);
    for (target, should_trigger) in [
        (source, false),
        (kindred, true),
        (legendary, true),
        (ordinary, false),
    ] {
        let mut game = base.clone();
        let spell = put(&mut game, attacker, "Opt", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(target)));
        assert_eq!(game.state.stack.len(), if should_trigger { 2 } else { 1 });
        if !should_trigger {
            continue;
        }
        let ward = game.state.stack.last().unwrap();
        assert_eq!(ward.source.unwrap().object, game.object_ref(target));
        assert_eq!(
            ward.attachment_trigger.as_ref().unwrap().grantor,
            game.object_ref(source)
        );
        game.move_object(source, Zone::Exile);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::DeclineResolutionMana);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    }
}

const TRANSFORMED_SCALING: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::ControlledTransformedPermanents,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const TRANSFORMED_GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledTransformedKeywordsAndWard {
                other: true,
                keywords: Keywords::FIRST_STRIKE,
                ward: 0,
            },
        ],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            0,
            TRANSFORMED_SCALING,
        )],
    },
];
const TRANSFORMED_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: TRANSFORMED_GROUPS,
    extras: &CardExtras {
        static_ability_groups: TRANSFORMED_GROUPS,
        scaling_modifiers: &[TRANSFORMED_SCALING],
        ..CardExtras::EMPTY
    },
    triggers: SOURCE.triggers,
    ..CardRules::EMPTY
};
const TRANSFORMED_GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantControlledTransformedPermanentsThisTurn(
            Keywords::VIGILANCE,
        )],
    ),
    ..CardRules::EMPTY
};

fn enter_back(game: &mut Game, player: Player, front: Card) -> CardId {
    let id = spawn(game, player, front, Zone::Exile);
    let entry = game
        .source_return_entry(game.object_ref(id), Zone::Exile, true, Some(player))
        .unwrap();
    game.stage_entries(vec![entry], None);
    settle(game);
    let face = game.object_view(id).face.unwrap();
    assert!(face.back);
    assert_eq!(face.transforms, 0);
    id
}

const TRANSFORM_DRAW_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledPermanentTransformsOrEntersTransformed,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfOptionalAbilityUnused { skip: 3 },
            Instruction::MayDraw { skip: 2 },
            Instruction::RecordOncePerTurn,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

fn reach_transform_draw_choice(game: &mut Game, player: Player) {
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    assert!(matches!(game.state.pending, Pending::EffectOptional { .. }));
}

#[test]
fn transform_draw_choice_is_consumed_only_by_acceptance() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TRANSFORM_DRAW_OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let iceberg = Card::from_name("Inverted Iceberg").unwrap();
    let from_back = enter_back(&mut game, player, iceberg);
    let from_front = spawn(&mut game, player, iceberg, Zone::Battlefield);
    let observer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opponent_back = enter_back(&mut game, opponent, iceberg);
    let ordinary = put(&mut game, player, "Hill Giant", Zone::Exile);
    game.move_object(ordinary, Zone::Battlefield);
    game.transform_permanent(game.object_ref(opponent_back));
    assert!(game.state.pending_triggers.is_empty());

    let front = game.object_ref(from_front);
    let back = game.object_ref(from_back);
    game.transform_permanents(&[front, back]);
    assert!(game.is_transformed(from_front));
    assert!(!game.is_transformed(from_back));
    assert_eq!(game.state.pending_triggers.len(), 2);
    for (packet, event) in game.state.pending_triggers.iter().zip([front, back]) {
        assert_eq!(packet.source.unwrap().object, game.object_ref(observer));
        assert_eq!(packet.controller, player);
        assert_eq!(packet.event_object.as_ref().unwrap().object, event);
    }
    game.prepare_triggers();
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    assert_eq!(game.state.stack.len(), 2);
    reach_transform_draw_choice(&mut game, player);

    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(
        declined.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    reach_transform_draw_choice(&mut declined, player);
    act(&mut declined, Action::ChooseOptional { accept: true });
    assert_eq!(
        declined.state.players[player.index()].cards_drawn_this_turn,
        1
    );

    let saved = game.snapshot();
    let accept = Action::ChooseOptional { accept: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == accept)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, accept);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    game.transform_permanent(front);
    enter_back(&mut game, player, iceberg);
    assert!(game.state.pending_triggers.is_empty());
    assert!(game.state.stack.is_empty());
}

#[test]
fn transformed_entry_and_flips_share_the_exact_observer_and_controller_limit() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TRANSFORM_DRAW_OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let original = game.object_ref(observer);
    let modal = put(&mut game, player, "Gwen Stacy", Zone::Hand);
    act(&mut game, Action::AnnounceBack { card: modal });
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.is_transformed(modal));
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.source.unwrap().object, original);
    assert_eq!(
        packet.event_object.as_ref().unwrap().object,
        game.object_ref(modal)
    );
    assert_eq!(packet.entering_object, Some(game.object_ref(modal)));

    game.change_controller(original, opponent);
    game.change_controller(game.object_ref(modal), opponent);
    reach_transform_draw_choice(&mut game, player);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    let borrowed = put(&mut game, player, "Inverted Iceberg", Zone::Battlefield);
    let borrowed = game.object_ref(borrowed);
    game.change_controller(borrowed, opponent);
    game.transform_permanent(borrowed);
    game.prepare_triggers();
    reach_transform_draw_choice(&mut game, opponent);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        1
    );

    game.change_controller(original, player);
    game.change_controller(borrowed, player);
    game.transform_permanent(borrowed);
    assert!(game.state.pending_triggers.is_empty());
    game.move_object(observer, Zone::Exile);
    game.move_object(observer, Zone::Battlefield);
    let returned = game.object_ref(observer);
    assert_ne!(original, returned);
    game.transform_permanent(borrowed);
    assert_eq!(
        game.state.pending_triggers[0].source.unwrap().object,
        returned
    );
    game.prepare_triggers();
    reach_transform_draw_choice(&mut game, player);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn transformed_counts_follow_physical_faces_and_temporary_grants_freeze_recipients() {
    let front = Card::from_name("@fixture/siege-front").unwrap();
    let _rules = fixture_rules::activate(&[
        (front.back_face().unwrap(), &TRANSFORMED_PROVIDER),
        (Card::from_name("Opt").unwrap(), &TRANSFORMED_GRANT),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = enter_back(&mut game, player, front);
    let iceberg = Card::from_name("Inverted Iceberg").unwrap();
    let enters_back = enter_back(&mut game, player, iceberg);
    let opponent_back = enter_back(&mut game, player.other(), iceberg);
    let turns_later = spawn(&mut game, player, iceberg, Zone::Battlefield);
    let copied_back = game.recipe(enters_back);
    let physical_copy = game.create_copy_groups_inner(
        player,
        &[TokenGroupView {
            token: copied_back.definition,
            amount: 1,
            tapped: false,
        }],
        &[Some(copied_back)],
        None,
    )[0];
    let single = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.apply_temporary_copy(
        game.object_ref(single),
        copied_back,
        CopyDeadline::EndOfTurn,
    );
    let modal = put(&mut game, player, "Gwen Stacy", Zone::Hand);
    act(&mut game, Action::AnnounceBack { card: modal });
    pay(&mut game);
    settle(&mut game);

    for id in [
        provider,
        enters_back,
        opponent_back,
        physical_copy.card,
        modal,
    ] {
        assert!(game.is_transformed(id));
    }
    for id in [turns_later, single] {
        assert!(!game.is_transformed(id));
    }
    for id in [enters_back, physical_copy.card, modal] {
        assert!(game.keywords(id).contains(Keywords::FIRST_STRIKE));
    }
    for id in [provider, opponent_back, turns_later, single] {
        assert!(!game.keywords(id).contains(Keywords::FIRST_STRIKE));
    }
    assert_eq!(stats(&game, provider), (6, 3));

    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    game.transform_permanent(physical_copy);
    game.transform_permanent(game.object_ref(turns_later));
    assert!(!game.is_transformed(physical_copy.card));
    assert!(game.is_transformed(turns_later));
    assert!(
        !game
            .keywords(physical_copy.card)
            .contains(Keywords::FIRST_STRIKE)
    );
    assert!(
        game.keywords(physical_copy.card)
            .contains(Keywords::VIGILANCE)
    );
    assert!(game.keywords(turns_later).contains(Keywords::FIRST_STRIKE));
    assert!(!game.keywords(turns_later).contains(Keywords::VIGILANCE));
    game.apply_temporary_copy(
        game.object_ref(enters_back),
        CopyRecipe::new(Card::from_name("Hill Giant").unwrap()),
        CopyDeadline::EndOfTurn,
    );
    assert!(game.is_transformed(enters_back));
    assert!(game.keywords(enters_back).contains(Keywords::FIRST_STRIKE));
    game.move_object(enters_back, Zone::Exile);
    assert!(!game.is_transformed(enters_back));
    assert_eq!(stats(&game, provider), (5, 3));
}

#[test]
fn transformed_ward_is_granted_to_the_exact_recipient_and_survives_its_provider() {
    let front = Card::from_name("@fixture/siege-front").unwrap();
    let _rules = fixture_rules::activate(&[(front.back_face().unwrap(), &TRANSFORMED_PROVIDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = enter_back(&mut game, player, front);
    let recipient = enter_back(
        &mut game,
        player,
        Card::from_name("Inverted Iceberg").unwrap(),
    );
    let spell = target_from_opponent(&mut game, recipient);
    assert_eq!(game.state.stack.len(), 2);
    let ward = game.state.stack.last().unwrap();
    assert_eq!(ward.source.unwrap().object, game.object_ref(recipient));
    assert_eq!(
        ward.attachment_trigger.as_ref().unwrap().grantor,
        game.object_ref(provider)
    );
    game.move_object(provider, Zone::Exile);
    assert!(!game.keywords(recipient).contains(Keywords::FIRST_STRIKE));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::DeclineResolutionMana);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(recipient).zone, Zone::Battlefield);
}
