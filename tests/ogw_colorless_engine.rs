//! Multiple "another colorless creature" providers share a single board inventory.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const CHECK: StatValue = StatValue::OtherControlledColorlessCreatures;
const AGGRESSOR: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(CHECK),
        )],
    }],
    ..CardRules::EMPTY
};
const REAVER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::If {
                guard: StepGuard::at_most(CHECK, 0),
                skip: 1,
            },
            Instruction::LoseLife(PlayerSet::Controller, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};

#[test]
fn haste_tracks_live_color_control_and_creature_type() {
    let provider = Card::from_name("Ornithopter").unwrap();
    let _fixture = fixture_rules::activate(&[(provider, &AGGRESSOR)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, provider, Zone::Battlefield);
        game.state.objects[source as usize].summoning_sick = true;
        let ally = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        put(&mut game, p, "Manalith", Zone::Battlefield);
        put(&mut game, p.other(), "Meteor Golem", Zone::Battlefield);
        put(&mut game, p, "Meteor Golem", Zone::Graveyard);
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        let attack = Action::Attack { card: source };
        reject(&mut game, attack.clone());
        game.set_color_effects(&[ally], 0, AnimationDuration::Permanent);
        assert!(game.legal_actions().contains(&attack));
        game.set_color_effects(&[ally], 2, AnimationDuration::Permanent);
        reject(&mut game, attack.clone());
        let token = spawn(
            &mut game,
            p,
            Card::from_catalogue_id(5267),
            Zone::Battlefield,
        );
        assert!(game.object_view(token).is_token());
        assert!(game.legal_actions().contains(&attack));
        game.state.objects[token as usize].controller = p.other();
        reject(&mut game, attack);
    }
}

#[test]
fn upkeep_always_triggers_and_checks_for_another_incarnation_at_resolution() {
    let provider = Card::from_name("Ornithopter").unwrap();
    let _fixture = fixture_rules::activate(&[(provider, &REAVER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, provider, Zone::Battlefield);
    let ally = put(&mut game, p, "Meteor Golem", Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.prepare_triggers();
    let mut untouched = game.clone();
    settle(&mut untouched);
    assert_eq!(untouched.state.players[p.index()].life, 20);
    game.move_object(ally, Zone::Exile);
    let mut alone = game.clone();
    settle(&mut alone);
    assert_eq!(alone.state.players[p.index()].life, 19);
    game.move_object(source, Zone::Exile);
    let mut departed = game.clone();
    settle(&mut departed);
    assert_eq!(departed.state.players[p.index()].life, 19);
    game.move_object(source, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 20);
}

#[test]
fn another_colorless_creature_scales_with_the_board_and_not_each_source_pair() {
    let provider = Card::from_name("Ornithopter").unwrap();
    let _fixture = fixture_rules::activate(&[(provider, &AGGRESSOR)]);
    let p = Player::P0;
    for (providers, others) in [(1, 171), (40, 40), (171, 40), (171, 171)] {
        let mut game = scenario(p);
        let sources: Vec<_> = (0..providers)
            .map(|_| spawn(&mut game, p, provider, Zone::Battlefield))
            .collect();
        let recipients: Vec<_> = (0..others)
            .map(|_| put(&mut game, p, "Grizzly Bears", Zone::Battlefield))
            .collect();
        game.state.step = Step::Blockers;
        for attacking in [false, true] {
            if attacking {
                game.set_color_effects(&recipients, 0, AnimationDuration::Permanent);
                for &card in sources.iter().chain(&recipients) {
                    game.state.objects[card as usize].tapped = true;
                    game.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(p.other())),
                        blocked: false,
                    });
                }
            }
            let budget = 200 * game.state.objects.len();
            Game::limit_next_legality_check(budget);
            let evaluation = game
                .check_work(|| ability_evaluation::evaluate_abilities(&game))
                .expect("one inventory across self grants");
            Game::limit_next_legality_check(budget);
            game.check_work(|| {
                let query = game.characteristic_query();
                for (&id, expected) in sources
                    .iter()
                    .map(|id| (id, providers > 1 || attacking))
                    .chain(recipients.iter().map(|id| (id, false)))
                {
                    assert_eq!(query.keywords(id).contains(Keywords::HASTE), expected);
                    assert_eq!(
                        evaluation.result.objects[id as usize]
                            .keywords
                            .contains(Keywords::HASTE),
                        expected
                    );
                }
            })
            .unwrap_or_else(|| panic!("query budget exceeded for {providers} providers and {others} recipients, attacking={attacking}"));
        }
    }
}
