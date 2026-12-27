//! Shared GRN Izzet stack and announcement rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const SPELL_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Spell));

const COUNTER_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(SPELL_TARGET, &[Instruction::CounterAndDamageController(2)]),
    ..CardRules::EMPTY
};
const COPY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        SPELL_TARGET,
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn counter_damage_uses_the_copy_controller_even_if_the_copy_cannot_be_countered() {
    let fork = Card::from_name("Impulse").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &COUNTER_DAMAGE), (fork, &COPY_SPELL)]);
    for protected in [false, true] {
        let mut game = scenario(P);
        let original = put(&mut game, P, "Opt", Zone::Hand);
        let copier = spawn(&mut game, P.other(), fork, Zone::Hand);
        let counter = put(&mut game, P, "Shock", Zone::Hand);
        cast(&mut game, original, None);
        act(&mut game, Action::Pass);
        cast(&mut game, copier, Some(Target::Spell(original)));
        pass_pair(&mut game);
        let copy = game.state.stack.last().unwrap();
        assert!(copy.is_copy);
        assert_eq!(copy.controller, P.other());
        let id = copy.id;
        if protected {
            game.state
                .uncounterable_spell_ids
                .get_or_insert_with(Default::default)
                .push(id);
        }
        let before = game.state.players.each_ref().map(|player| player.life);
        cast(&mut game, counter, Some(Target::Stack(id)));
        pass_pair(&mut game);
        assert_eq!(game.state.stack.iter().any(|item| item.id == id), protected);
        assert_eq!(game.object_view(original).zone, Zone::Stack);
        assert_eq!(
            game.state.players.each_ref().map(|player| player.life),
            [before[0], before[1] - 2]
        );
    }
}

const FIXED_DESTINATION_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::OnlyTargeted {
                filter: &CastFilter::InstantSorcery,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCastSpellToOtherCreature],
    }],
    ..CardRules::EMPTY
};
const FILTERED_CREATURE: TargetSpec = TargetSpec::one(TargetRule::Filtered {
    base: &TargetRule::Creature,
    predicate: &TargetPredicate::WithoutName("Hill Giant"),
});
const REPEATED_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[FILTERED_CREATURE, FILTERED_CREATURE]),
        &[],
    ),
    ..CardRules::EMPTY
};

fn spell_copy_trigger_count(game: &Game) -> usize {
    game.state
        .stack
        .iter()
        .filter(|packet| matches!(packet.kind, StackKind::TriggeredAbility { .. }))
        .count()
}

#[test]
fn fixed_spell_copy_uses_all_groups_and_rechecks_eligible_nontargeted_choices() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &FIXED_DESTINATION_OBSERVER),
        (opt, &REPEATED_TARGETS),
    ]);
    let mut game = scenario(P);
    let source = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let forbidden = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, P, opt, Zone::Hand);

    let mut unavailable_at_cast = game.clone();
    unavailable_at_cast.move_object(other, Zone::Graveyard);
    announce(
        &mut unavailable_at_cast,
        spell,
        &[Target::Card(source), Target::Card(source)],
    );
    assert_eq!(spell_copy_trigger_count(&unavailable_at_cast), 0);
    let mut mixed = game.clone();
    announce(
        &mut mixed,
        spell,
        &[Target::Card(source), Target::Card(other)],
    );
    assert_eq!(spell_copy_trigger_count(&mixed), 0);

    announce(
        &mut game,
        spell,
        &[Target::Card(source), Target::Card(source)],
    );
    assert_eq!(spell_copy_trigger_count(&game), 1);

    let mut unavailable_at_resolution = game.clone();
    unavailable_at_resolution.move_object(other, Zone::Graveyard);
    pass_pair(&mut unavailable_at_resolution);
    assert_eq!(unavailable_at_resolution.state.pending, Pending::Priority);
    assert_eq!(unavailable_at_resolution.state.stack.len(), 1);

    game.move_object(source, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::EffectChoice { player: P });
    let selected = Action::ChooseEffectObject {
        object: game.object_ref(other),
    };
    for id in [forbidden, opposing] {
        let invalid = Action::ChooseEffectObject {
            object: game.object_ref(id),
        };
        reject(&mut game, invalid);
    }

    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == selected)
        .unwrap();
    let checkpoint = game.snapshot();
    let mut fork = game.clone();
    let revision = fork.revision();
    fork.apply_index(P, revision, index).unwrap();
    act(&mut game, selected.clone());
    assert_eq!(game.snapshot(), fork.snapshot());
    fork.restore(&checkpoint).unwrap();
    act(&mut fork, selected);
    assert_eq!(game.snapshot(), fork.snapshot());
    assert_eq!(spell_copy_trigger_count(&game), 0);

    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(
        copy.targets
            .iter()
            .map(|bound| (bound.group, bound.target))
            .collect::<Vec<_>>(),
        [(0, Target::Card(other)), (1, Target::Card(other))]
    );
    assert_eq!(game.state.players[P.index()].spells_cast_this_turn, 1);
    assert_eq!(game.state.stack.len(), 2);
}
