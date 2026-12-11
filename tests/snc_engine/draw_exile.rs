use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const OPPONENT_UPKEEP: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::Opponent,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReplaceNextDrawWithTopExilePlay(
            PlayerSet::Opponent,
        )],
    }],
    ..CardRules::EMPTY
};

const DRAW_ONE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};

const DOUBLE_DRAW: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::DoubleDraw],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn opponent_upkeep_replaces_the_first_actual_draw_opportunity_only() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &OPPONENT_UPKEEP),
        (Card::from_name("Quick Study").unwrap(), &DRAW_ONE),
    ]);
    for affected in [Player::P0, Player::P1] {
        let mut game = scenario(affected);
        let source = put(&mut game, affected.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, affected, "Quick Study", Zone::Hand);
        let second = put(&mut game, affected, "Shock", Zone::Library);
        let first = put(&mut game, affected, "Island", Zone::Library);
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        game.move_object(source, Zone::Graveyard);
        settle(&mut game);
        assert!(
            game.observe(affected.other())
                .objects
                .iter()
                .all(|o| o.id != first)
        );

        let mut expired = game.clone();
        expired.finish_cleanup();
        expired.draw_many_interruptible(affected, 1);
        assert_eq!(expired.object_view(first).zone, Zone::Hand);

        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.object_view(first).zone, Zone::Exile);
        assert_eq!(game.object_view(second).zone, Zone::Library);
        assert_eq!(
            game.state.players[affected.index()].cards_drawn_this_turn,
            0
        );
        let permission = game.observe(affected).exile_permissions[0].clone();
        assert_eq!(permission.object, game.object_ref(first));
        assert_eq!(permission.player, affected);
        assert_eq!(permission.expiry, ExilePlayExpiry::Turn(game.state.turn));
        assert!(!permission.cast_only);
        reject(&mut game, Action::PlayLand { card: first });

        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::Draw);
        assert_eq!(game.object_view(second).zone, Zone::Hand);
        assert_eq!(
            game.state.players[affected.index()].cards_drawn_this_turn,
            1
        );
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::Main1);
        act(&mut game, Action::PlayLand { card: first });
        assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    }
}

#[test]
fn the_affected_player_orders_exile_against_draw_count_replacements() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &OPPONENT_UPKEEP),
        (Card::from_name("Quick Study").unwrap(), &DRAW_ONE),
        (Card::from_name("Bear Cub").unwrap(), &DOUBLE_DRAW),
    ]);
    let affected = Player::P0;
    let mut game = scenario(affected);
    let source = put(&mut game, affected.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, affected, "Quick Study", Zone::Hand);
    let doubler = put(&mut game, affected, "Bear Cub", Zone::Battlefield);
    let quantum = put(&mut game, affected, "Quantum Riddler", Zone::Battlefield);
    let top = game.top_library_card(affected).unwrap();
    let source = game.object_ref(source);
    let doubler = game.object_ref(doubler);
    let quantum = game.object_ref(quantum);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    let choice = game.observe(affected).draw_replacement.unwrap();
    assert_eq!(choice.player, affected);
    assert_eq!(choice.additional_sources, [quantum]);
    assert_eq!(choice.doubling_sources, [doubler]);
    assert_eq!(choice.exile_sources, [source]);
    let exile = Action::ChooseDrawExileReplacement { source };
    let before = game.snapshot();
    assert_eq!(
        game.apply(affected.other(), exile.clone()),
        Err(Error::WrongActor)
    );
    assert_eq!(game.snapshot(), before);
    assert!(
        game.observe(affected.other())
            .objects
            .iter()
            .all(|o| o.id != top)
    );

    let mut exiled_first = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == exile)
        .unwrap();
    exiled_first
        .apply_index(affected, game.revision(), index)
        .unwrap();
    act(&mut game, exile.clone());
    assert_eq!(game.snapshot(), exiled_first.snapshot());
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    assert_eq!(
        game.state.players[affected.index()].cards_drawn_this_turn,
        0
    );

    game.restore(&before).unwrap();
    act(&mut game, Action::ChooseDrawReplacement { source: quantum });
    assert_eq!(
        game.observe(affected)
            .draw_replacement
            .unwrap()
            .doubling_sources,
        [doubler]
    );
    act(&mut game, exile);
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    assert_eq!(
        game.state.players[affected.index()].cards_drawn_this_turn,
        2
    );

    game.restore(&before).unwrap();
    act(&mut game, Action::ChooseDrawReplacement { source: doubler });
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    assert_eq!(
        game.state.players[affected.index()].cards_drawn_this_turn,
        2
    );
}

#[test]
fn an_empty_library_replacement_can_be_consumed_or_left_for_a_later_draw() {
    let affected = Player::P1;
    let mut game = scenario(affected);
    let source = put(&mut game, affected.other(), "Hill Giant", Zone::Battlefield);
    let source = game.object_ref(source);
    let library = game.state.players[affected.index()].library.clone();
    for card in library {
        game.move_object(card, Zone::Exile);
    }
    game.replace_next_draw_with_top_exile_play(affected, source);
    game.replace_next_draw_with_top_exile_play(affected, source);
    let mut duplicate = game.clone();
    duplicate.draw_many_interruptible(affected, 2);
    assert!(!duplicate.state.players[affected.index()].attempted_empty_draw);
    duplicate.draw_many_interruptible(affected, 1);
    assert!(duplicate.state.players[affected.index()].attempted_empty_draw);

    let skip = put(&mut game, affected, "Living Conundrum", Zone::Battlefield);
    let skip = game.object_ref(skip);
    game.draw_many_interruptible(affected, 1);
    let choice = game.observe(affected).draw_replacement.unwrap();
    assert_eq!(choice.skip_empty_sources, [skip]);
    assert_eq!(choice.exile_sources, [source]);

    let mut kept = game.clone();
    act(&mut game, Action::ChooseDrawExileReplacement { source });
    act(
        &mut kept,
        Action::ChooseSkipEmptyDrawReplacement { source: skip },
    );
    for (mut branch, second) in [(game, Zone::Hand), (kept, Zone::Exile)] {
        let second_card = put(&mut branch, affected, "Shock", Zone::Library);
        let first_card = put(&mut branch, affected, "Island", Zone::Library);
        branch.draw_many_interruptible(affected, 2);
        assert_eq!(branch.object_view(first_card).zone, Zone::Exile);
        assert_eq!(branch.object_view(second_card).zone, second);
        assert!(!branch.state.players[affected.index()].attempted_empty_draw);
    }
}
