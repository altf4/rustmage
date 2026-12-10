use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const SACRIFICE_CHAIN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MaySacrificeRememberCardTypes {
                filter: SacrificeFilter {
                    kinds: 1 | 2 | 16 | 32 | 64,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                skip: 3,
            },
            Instruction::OpponentMaySacrificeMatchingCardType { skip_if_paid: 2 },
            Instruction::LoseLife(PlayerSet::Opponent, 2),
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

const PROTECTED_PERMANENTS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentsCannotBeSacrificed],
    }],
    ..CardRules::EMPTY
};

fn resolve_end_step_trigger(game: &mut Game) {
    game.state.step = Step::Main2;
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn open_end_step(game: &mut Game, player: Player) {
    resolve_end_step_trigger(game);
    assert_eq!(game.state.pending, Pending::EffectChoice { player });
}

fn sacrifice(game: &Game, id: CardId) -> Action {
    Action::Sacrifice {
        object: game.object_ref(id),
    }
}

fn animate(game: &mut Game, permanent: CardId) {
    game.change_object_form(
        game.object_ref(permanent),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((3, 3)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        },
        AnimationTypeMode::AddCreature,
    );
}

fn check_payoff(game: &Game, player: Player, happened: bool) {
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(
        game.state.players[player.other().index()].life,
        if happened { 18 } else { 20 }
    );
    assert_eq!(
        game.state.players[player.index()].cards_drawn_this_turn,
        u64::from(happened)
    );
}

#[test]
fn opponent_matches_either_live_type_from_an_actual_redirected_sacrifice() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SACRIFICE_CHAIN)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let offering = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        animate(&mut game, offering);
        let matching_artifact = put(&mut game, opponent, "Candy Trail", Zone::Battlefield);
        let matching_creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let wrong_type = put(&mut game, opponent, "Forest", Zone::Battlefield);
        let mine = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.grant_keyword_effects(
            &[matching_creature],
            game.object_ref(matching_creature),
            Keywords::HEXPROOF,
        );
        put(&mut game, opponent, "Rest in Peace", Zone::Battlefield);
        open_end_step(&mut game, player);
        let action = sacrifice(&game, offering);
        act(&mut game, action);
        assert_eq!(game.object_view(offering).zone, Zone::Exile);
        assert_eq!(
            game.state.pending,
            Pending::EffectChoice { player: opponent }
        );
        let candidates = [
            game.object_ref(matching_artifact),
            game.object_ref(matching_creature),
        ];
        for viewer in [player, opponent] {
            let view = game.observe(viewer).effect_choice.unwrap();
            assert_eq!(view.kind, EffectChoiceKind::Sacrifice);
            assert_eq!(view.candidates, candidates);
        }
        for id in [wrong_type, mine] {
            let action = sacrifice(&game, id);
            reject(&mut game, action);
        }
        let pending = game.snapshot();
        for id in [matching_artifact, matching_creature] {
            game.restore(&pending).unwrap();
            let action = sacrifice(&game, id);
            let index = game
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            let mut indexed = game.clone();
            indexed
                .apply_index(opponent, indexed.revision(), index)
                .unwrap();
            act(&mut game, action);
            assert_eq!(game.snapshot(), indexed.snapshot());
            assert_eq!(game.object_view(id).zone, Zone::Exile);
            check_payoff(&game, player, false);
        }
        game.restore(&pending).unwrap();
        act(&mut game, Action::DeclineEffectPayment);
        check_payoff(&game, player, true);
    }
}

#[test]
fn animated_battle_keeps_its_high_type_bit_for_the_follow_on() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SACRIFICE_CHAIN)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let sacrifice_battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    let match_battle = put(
        &mut game,
        opponent,
        "@fixture/siege-front",
        Zone::Battlefield,
    );
    for (id, protector) in [(sacrifice_battle, opponent), (match_battle, player)] {
        game.add_counter(id, CounterKind::Defense, 4);
        game.set_battle_protector(game.object_ref(id), protector);
    }
    animate(&mut game, sacrifice_battle);
    open_end_step(&mut game, player);
    let action = sacrifice(&game, sacrifice_battle);
    act(&mut game, action);
    assert_eq!(
        game.state.pending,
        Pending::EffectChoice { player: opponent }
    );
    let action = sacrifice(&game, match_battle);
    act(&mut game, action);
    assert_eq!(game.object_view(match_battle).zone, Zone::Graveyard);
    check_payoff(&game, player, false);
}

#[test]
fn legal_replacement_modified_payments_count_but_decline_and_prohibition_do_not() {
    struct ResetPrevention;
    impl Drop for ResetPrevention {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
        }
    }
    let _prevention = ResetPrevention;
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &SACRIFICE_CHAIN),
        (Card::from_name("Short Bow").unwrap(), &PROTECTED_PERMANENTS),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let matcher = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let select_source = sacrifice(&game, source);
    let select_matcher = sacrifice(&game, matcher);

    let mut controller_prohibited = game.clone();
    put(
        &mut controller_prohibited,
        player,
        "Short Bow",
        Zone::Battlefield,
    );
    resolve_end_step_trigger(&mut controller_prohibited);
    assert_eq!(
        controller_prohibited.object_view(source).zone,
        Zone::Battlefield
    );
    check_payoff(&controller_prohibited, player, false);

    let mut opponent_prohibited = game.clone();
    put(
        &mut opponent_prohibited,
        opponent,
        "Short Bow",
        Zone::Battlefield,
    );
    open_end_step(&mut opponent_prohibited, player);
    act(&mut opponent_prohibited, select_source.clone());
    assert_eq!(
        opponent_prohibited.object_view(matcher).zone,
        Zone::Battlefield
    );
    check_payoff(&opponent_prohibited, player, true);

    open_end_step(&mut game, player);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    assert_eq!(declined.object_view(source).zone, Zone::Battlefield);
    check_payoff(&declined, player, false);

    let mut prevented = game.clone();
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(game.object_ref(source))));
    act(&mut prevented, select_source.clone());
    assert_eq!(prevented.object_view(source).zone, Zone::Battlefield);
    assert_eq!(
        prevented.state.pending,
        Pending::EffectChoice { player: opponent }
    );
    act(&mut prevented, Action::DeclineEffectPayment);
    check_payoff(&prevented, player, true);

    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(game.object_ref(matcher))));
    act(&mut game, select_source);
    act(&mut game, select_matcher);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(matcher).zone, Zone::Battlefield);
    check_payoff(&game, player, false);
}
