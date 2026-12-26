use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Targeted {
                    filter: &CastFilter::InstantSorcery,
                    target: CastTarget::Creature(CastRelation::You),
                },
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileResolvingCastThenReturnAtEndStep { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedExiledObjectsToHand],
        },
    ],
    ..CardRules::EMPTY
};
const TWO_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};
const REBOUND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    keywords: Keywords::REBOUND,
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn enter_end_step(game: &mut Game) {
    game.begin_step(Step::Main2);
    pass_pair(game);
    assert_eq!(game.state.step, Step::End);
}

fn has_return(game: &Game, player: Player) -> bool {
    game.observe(player)
        .delayed_steps
        .is_some_and(|rows| !rows.is_empty())
}

#[test]
fn the_exact_spell_returns_on_the_opponents_end_step_after_control_changes_and_source_departure() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    for caster in [Player::P0, Player::P1] {
        let mut game = scenario(caster.other());
        let provider = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
        let target = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, caster, "Giant Growth", Zone::Hand);
        let source = game.object_ref(provider);
        act(&mut game, Action::Pass);
        cast(&mut game, spell, Some(Target::Card(target)));
        assert_eq!(game.state.stack.len(), 2);
        assert_eq!(game.state.stack[1].controller, caster);
        assert_eq!(
            game.state.stack[1].cast_event.as_ref().unwrap().object,
            game.object_ref(spell)
        );
        game.record_control(source, caster.other(), None);
        game.move_object(provider, Zone::Graveyard);
        let target_incarnation = game.object_ref(target);
        game.record_control(target_incarnation, caster.other(), None);
        pass_pair(&mut game);
        let spell_ref = game.object_ref(spell);
        game.change_controller(spell_ref, caster.other());
        assert_eq!(game.state.stack[0].controller, caster.other());
        pass_pair(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        assert_eq!(stats(&game, target), (5, 5));
        let exiled = game.object_ref(spell);
        let scheduled = game.observe(caster).delayed_steps.unwrap();
        assert_eq!(scheduled.len(), 1);
        assert_eq!(scheduled[0].item.controller, caster);
        assert_eq!(scheduled[0].item.source.unwrap().object, source);
        assert_eq!(
            scheduled[0].item.event_object.as_ref().unwrap().object,
            exiled
        );
        assert_eq!(scheduled[0].active_player, None);

        enter_end_step(&mut game);
        assert_eq!(game.state.active, caster.other());
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack[0].controller, caster);
        let mut stale = game.clone();
        stale.move_object(spell, Zone::Exile);
        assert_ne!(stale.object_ref(spell), exiled);
        settle(&mut stale);
        assert_eq!(stale.object_view(spell).zone, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Hand);
        assert_eq!(game.object_view(spell).owner, caster);
        assert!(!has_return(&game, caster));
    }
}

#[test]
fn only_successful_resolution_of_a_qualifying_cast_exiles_the_card() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &PROVIDER),
        (named("Giant Growth"), &TWO_TARGETS),
    ]);
    let caster = Player::P0;
    let mut game = scenario(caster);
    put(&mut game, caster, "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
    let other_own = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, caster.other(), "Bear Cub", Zone::Battlefield);
    let other_enemy = put(&mut game, caster.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, caster, "Giant Growth", Zone::Hand);
    let negate = put(&mut game, caster.other(), "Negate", Zone::Hand);
    let mut opposing_only = game.clone();
    announce(
        &mut opposing_only,
        spell,
        &[Target::Card(enemy), Target::Card(other_enemy)],
    );
    assert_eq!(opposing_only.state.stack.len(), 1);
    settle(&mut opposing_only);
    assert_eq!(opposing_only.object_view(spell).zone, Zone::Graveyard);
    assert!(!has_return(&opposing_only, caster));

    announce(
        &mut game,
        spell,
        &[Target::Card(own), Target::Card(other_own)],
    );
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);

    let mut countered = game.clone();
    act(&mut countered, Action::Pass);
    cast(&mut countered, negate, Some(Target::Spell(spell)));
    settle(&mut countered);
    assert_eq!(countered.object_view(spell).zone, Zone::Graveyard);
    assert!(!has_return(&countered, caster));

    let mut illegal = game.clone();
    illegal.move_object(own, Zone::Graveyard);
    illegal.move_object(other_own, Zone::Graveyard);
    settle(&mut illegal);
    assert_eq!(illegal.object_view(spell).zone, Zone::Graveyard);
    assert!(!has_return(&illegal, caster));

    let life = game.state.players[caster.index()].life;
    game.move_object(own, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.state.players[caster.index()].life, life + 1);
    assert!(has_return(&game, caster));
}

#[test]
fn uncast_copies_and_foreign_owned_casts_cannot_schedule_a_hand_return() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PROVIDER), (named("Quick Study"), &COPY)]);
    let caster = Player::P0;
    let mut game = scenario(caster);
    put(&mut game, caster, "Hill Giant", Zone::Battlefield);
    let target = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, caster, "Giant Growth", Zone::Hand);
    let copy_spell = put(&mut game, caster, "Quick Study", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    pass_pair(&mut game);
    cast(&mut game, copy_spell, Some(Target::Spell(spell)));
    pass_pair(&mut game);
    act(&mut game, Action::FinishStackTargets);
    assert_eq!(game.state.stack.len(), 2);
    assert!(game.state.stack[1].is_copy);
    let copy = game.state.stack[1].source.unwrap().id;
    pass_pair(&mut game);
    assert!(!has_return(&game, caster));
    assert_eq!(game.object_view(copy).zone, Zone::Outside);
    pass_pair(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.observe(caster).delayed_steps.unwrap().len(), 1);

    let mut foreign = scenario(caster);
    put(&mut foreign, caster, "Hill Giant", Zone::Battlefield);
    let target = put(&mut foreign, caster, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut foreign, caster.other(), "Giant Growth", Zone::Exile);
    foreign.grant_exile_play_permission(caster, foreign.object_ref(spell), false);
    act(&mut foreign, Action::AnnounceExile { card: spell });
    act(
        &mut foreign,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut foreign);
    assert_eq!(foreign.state.stack.len(), 2);
    settle(&mut foreign);
    assert_eq!(foreign.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(foreign.object_view(spell).owner, caster.other());
    assert!(!has_return(&foreign, caster));
}

#[test]
fn choosing_between_rebound_and_exile_to_return_only_schedules_the_selected_trigger() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &PROVIDER),
        (named("Giant Growth"), &REBOUND),
    ]);
    let caster = Player::P0;
    let mut game = scenario(caster);
    put(&mut game, caster, "Hill Giant", Zone::Battlefield);
    let target = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, caster, "Giant Growth", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let trigger = game.state.stack[1].id;
    pass_pair(&mut game);
    pass_pair(&mut game);

    assert!(
        game.observe(caster.other())
            .zone_replacement_choice
            .is_none()
    );
    let choice = game.observe(caster).zone_replacement_choice.unwrap();
    let returning = ZoneReplacementKind::ExileOnResolutionReturn { trigger };
    assert_eq!(choice.choices, [ZoneReplacementKind::Rebound, returning]);
    let before = game.snapshot();
    let action = Action::ChooseZoneReplacement { effect: returning };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(caster, game.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    let delayed = game.observe(caster).delayed_steps.unwrap();
    assert_eq!(delayed.len(), 1);
    assert_eq!(delayed[0].steps, [Step::End]);

    indexed.restore(&before).unwrap();
    act(
        &mut indexed,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Rebound,
        },
    );
    assert_eq!(indexed.object_view(spell).zone, Zone::Exile);
    let delayed = indexed.observe(caster).delayed_steps.unwrap();
    assert_eq!(delayed.len(), 1);
    assert_eq!(delayed[0].steps, [Step::Upkeep]);
    enter_end_step(&mut indexed);
    assert_eq!(indexed.object_view(spell).zone, Zone::Exile);
    assert!(indexed.state.stack.is_empty());
}
