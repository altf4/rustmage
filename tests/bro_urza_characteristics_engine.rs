use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DISCOUNT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReduceSpellCostsOfKindsThisTurn {
            kinds: 4 | 8 | 16,
            amount: 2,
        }],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::CreateCopyTokenWithExceptions {
            subject: Subject::Targets,
            amount: 1,
            exceptions: CopyExceptions {
                add_card_types: 1,
                add_soldier_subtype: true,
                base: Some((1, 1)),
                ..CopyExceptions::NONE
            },
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_kind_discount_is_public_stacks_and_reduces_only_generic_payment() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &DISCOUNT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let grant = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    for (name, expected) in [
        ("Goldvein Pick", 0),
        ("Divination", 1),
        ("Quick Study", 1),
        ("Hill Giant", 4),
    ] {
        let mut branch = game.clone();
        let spell = put(&mut branch, player, name, Zone::Hand);
        cast(&mut branch, spell, None);
        assert_eq!(
            branch.state.stack[0].cast.unwrap().mana_spent(),
            expected,
            "{name}"
        );
    }
    assert_eq!(
        game.turn_spell_reduction(player, Card::Divination, 16 | 8, GrantedSubtypes::default()),
        2
    );
    let second = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, second, None);
    settle(&mut game);
    for viewer in [player, player.other()] {
        assert_eq!(
            game.observe(viewer).players[player.index()].kind_spell_reductions,
            [KindSpellReductionView {
                kinds: 4 | 8 | 16,
                generic: 4
            }]
        );
    }
    game.finish_cleanup();
    assert!(
        game.observe(player).players[player.index()]
            .kind_spell_reductions
            .is_empty()
    );
}

#[test]
fn the_soldier_copy_keeps_the_original_artifact_subtype_and_is_itself_copiable() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let blueprint = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(blueprint)));
    settle(&mut game);
    let copy = game.controlled_token_ids(player).next().unwrap();
    let recipe = game.copiable_recipe(game.object_ref(copy));
    let next = game.create_copy_groups_inner(
        player,
        &[TokenGroupView {
            token: recipe.definition,
            amount: 1,
            tapped: false,
        }],
        &[Some(recipe)],
        None,
    )[0];
    assert!(!game.advance_entries());
    for id in [copy, next.card] {
        let view = game.object_view(id);
        assert_eq!(view.kinds & 17, 17);
        assert!(view.has_subtype("Equipment") && view.has_subtype("Soldier"));
        assert_eq!((view.power, view.toughness), (1, 1));
    }
    assert!(!game.object_view(blueprint).is_creature());
}
