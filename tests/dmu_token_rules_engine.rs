use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const CLUE: Card = Card::from_catalogue_id(5296);
const KNIGHT: Card = Card::from_catalogue_id(6073);
const SOLDIER: Card = Card::from_catalogue_id(6973);
const ADD_SOLDIER: ReplacementSpec = ReplacementSpec::AddCreatureToken(SOLDIER);
const TOKEN_ADDER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, ADD_SOLDIER)],
    }],
    extras: &CardExtras {
        replacement_effects: &[ADD_SOLDIER],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const MIXED_BATCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokenBatch(&[
            TokenGroupView {
                token: CLUE,
                amount: 1,
                tapped: false,
            },
            TokenGroupView {
                token: KNIGHT,
                amount: 1,
                tapped: true,
            },
        ])],
    ),
    ..CardRules::EMPTY
};
const BLACK: u8 = 1 << ChoiceColor::Black as usize;
const RED: u8 = 1 << ChoiceColor::Red as usize;
const GREEN: u8 = 1 << ChoiceColor::Green as usize;
const COPY_DEATH: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledLegendaryCreatureDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCreatureFromDeathEvent(&CopyExceptions {
            base: Some((2, 2)),
            add_colors: BLACK,
            add_zombie_subtype: true,
            remove_legendary: true,
            ..CopyExceptions::NONE
        })],
    }],
    ..CardRules::EMPTY
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyCreaturesRememberControllers],
    ),
    ..CardRules::EMPTY
};

fn tokens(game: &Game, player: Player) -> Vec<ObjectView> {
    game.controlled_token_ids(player)
        .map(|id| game.object_view(id))
        .collect()
}

#[test]
fn a_mixed_creature_creation_is_one_replacement_event_chosen_by_its_creator() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &TOKEN_ADDER),
        (Card::Divination, &MIXED_BATCH),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let queen = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let doubler = put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    assert!(tokens(&game, player).is_empty());

    let pending = game.snapshot();
    for (first, soldiers) in [(queen, 2), (doubler, 1)] {
        game.restore(&pending).unwrap();
        let action = Action::ChooseReplacement {
            source: game.object_ref(first),
            ability: 0,
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);

        let created = tokens(&game, player);
        for (kind, count, tapped) in [
            (CLUE, 2, false),
            (KNIGHT, 2, true),
            (SOLDIER, soldiers, true),
        ] {
            let group: Vec<_> = created
                .iter()
                .filter(|object| object.card == kind)
                .collect();
            assert_eq!(group.len(), count);
            assert!(group.iter().all(|object| object.tapped == tapped));
        }
        assert!(
            created
                .iter()
                .filter(|object| object.card == SOLDIER)
                .all(|object| {
                    (object.power, object.toughness) == (1, 1)
                        && !object.keywords.contains(Keywords::VIGILANCE)
                })
        );
    }
}

#[test]
fn creature_copy_qualifies_by_its_recipe_and_added_soldier_enters_attacking() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &TOKEN_ADDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);

    game.stage_fixed_token_batch(
        player,
        &[TokenGroupView {
            token: CLUE,
            amount: 1,
            tapped: false,
        }],
    );
    assert!(!game.advance_replacements(false));
    assert_eq!(tokens(&game, player).len(), 1);

    let recipe = CopyRecipe::new(CLUE).with_exceptions(CopyExceptions {
        base: Some((2, 2)),
        add_card_types: 1,
        add_keywords: Keywords::VIGILANCE,
        ..CopyExceptions::NONE
    });
    game.stage_copy_creation(player.other(), recipe, 1);
    assert!(!game.advance_replacements(false));
    assert_eq!(tokens(&game, player.other()).len(), 1);
    assert_eq!(tokens(&game, player).len(), 1);

    game.state.step = Step::Attackers;
    game.stage_attacking_token_recipe(player, recipe);
    assert!(!game.advance_replacements(false));
    let created = tokens(&game, player);
    assert_eq!(created.len(), 3);
    let attacking: Vec<_> = created.iter().filter(|object| object.attacking).collect();
    assert_eq!(attacking.len(), 2);
    assert!(
        attacking
            .iter()
            .all(|object| object.tapped && object.is_creature())
    );
    let soldier = attacking
        .iter()
        .find(|object| object.card == SOLDIER)
        .unwrap();
    assert!(!soldier.keywords.contains(Keywords::VIGILANCE));
    let copy = attacking.iter().find(|object| object.card == CLUE).unwrap();
    assert!(copy.keywords.contains(Keywords::VIGILANCE));
}

#[test]
fn an_exact_other_legendary_token_gives_its_copiable_values_even_in_a_joint_death() {
    let source_definition = Card::from_name("Gisa, the Hellraiser").unwrap();
    let donor = Card::from_name("Fynn, the Fangbearer").unwrap();
    let _rules =
        fixture_rules::activate(&[(source_definition, &COPY_DEATH), (Card::Divination, &SWEEP)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, source_definition, Zone::Battlefield);
        assert!(game.object_view(source).is_legendary());
        let recipe = CopyRecipe::new(donor).with_exceptions(CopyExceptions {
            base: Some((3, 4)),
            add_colors: RED,
            add_card_types: 16,
            add_keywords: Keywords::FLYING,
            ..CopyExceptions::NONE
        });
        game.stage_copy_creation(player.other(), recipe, 1);
        assert!(!game.advance_entries());
        let mut original = tokens(&game, player.other());
        let original = original.pop().unwrap();
        assert!(original.is_legendary());
        assert_eq!(original.colors, RED | GREEN);
        assert_eq!((original.power, original.toughness), (3, 4));

        let ordinary = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        game.move_object(ordinary, Zone::Graveyard);
        assert!(game.state.pending_triggers.is_empty());
        let mut alone = game.clone();
        alone.move_object(source, Zone::Graveyard);
        assert!(alone.state.pending_triggers.is_empty());
        let mut opposing = game.clone();
        opposing.move_object(original.id, Zone::Graveyard);
        assert!(opposing.state.pending_triggers.is_empty());

        game.change_controller(original.reference, player);
        game.add_counter(original.id, CounterKind::PlusOne, 1);
        game.grant_keyword_effects(&[original.id], original.reference, Keywords::HASTE);
        let mut exiled = game.clone();
        exiled.move_object(original.id, Zone::Exile);
        assert!(exiled.state.pending_triggers.is_empty());

        let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert!(tokens(&game, player).is_empty());
        assert_eq!(game.state.stack.len(), 1);
        assert!(game.state.stack[0].targets.is_empty());

        let pending = game.snapshot();
        let mut branch = game.clone();
        settle(&mut branch);
        settle(&mut game);
        assert_eq!(game.snapshot(), branch.snapshot());
        branch.restore(&pending).unwrap();
        assert_eq!(branch.snapshot(), pending);

        let created = tokens(&game, player);
        assert_eq!(created.len(), 1);
        let token = &created[0];
        assert_ne!(token.reference, original.reference);
        assert_eq!(
            (token.card, token.owner, token.controller),
            (donor, player, player)
        );
        assert_eq!((token.power, token.toughness), (2, 2));
        assert_eq!(token.colors, BLACK | RED | GREEN);
        assert_eq!(token.kinds, 17);
        assert!(!token.is_legendary());
        assert!(game.has_subtype(token.id, "Zombie"));
        assert!(game.has_subtype(token.id, "Human"));
        assert!(token.keywords.contains(Keywords::DEATHTOUCH));
        assert!(token.keywords.contains(Keywords::FLYING));
        assert!(!token.keywords.contains(Keywords::HASTE));
        assert_eq!(token.counters.plus_one, 0);
    }
}
