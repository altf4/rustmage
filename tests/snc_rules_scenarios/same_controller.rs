use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const MATCHING_PAIR: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Grouped {
                base: &TargetRule::Creature,
                constraint: TargetGroupConstraint::SameController,
            },
            min: 2,
            max: 2,
        }),
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeAmongTargetGroup(0),
            players: PlayerSet::TargetController,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};

fn choose_target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn attempt_resolution(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn matching_pair_indexes_both_controllers_once() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &MATCHING_PAIR)]);
    let p = Player::P0;
    for n in [16, 128, 512] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, "Shock", Zone::Hand);
        let isolated = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let rest: Vec<_> = (0..n)
            .map(|_| put(&mut game, p.other(), "Bear Cub", Zone::Battlefield))
            .collect();
        act(&mut game, Action::AnnounceCast { card: spell });
        Game::take_target_walks();
        let menu = game.legal_action_space();
        let visits = Game::take_target_walks();
        assert!(!menu.manual_actions);
        assert_eq!(
            menu.choices[1..],
            rest.iter().copied().map(choose_target).collect::<Vec<_>>()
        );
        assert!(visits <= 2, "{n} candidates took {visits} target walks");
        let before = game.snapshot();
        assert_eq!(
            game.apply(p, choose_target(isolated)),
            Err(Error::IllegalAction)
        );
        assert_eq!(game.snapshot(), before);
        assert!(Game::take_target_walks() <= 2);
        reject(&mut game, choose_target(CardId::MAX));
        assert_eq!(
            Game::take_target_walks(),
            0,
            "invalid ID should bypass target enumeration"
        );
        let mut by_index = game.clone();
        by_index.apply_index(p, game.revision(), n).unwrap();
        game.apply(p, choose_target(rest[n - 1])).unwrap();
        assert_eq!(game.snapshot(), by_index.snapshot());
        let choices = game.legal_actions();
        assert_eq!(choices.len(), n);
        assert!(!choices.contains(&choose_target(isolated)));
        assert!(!choices.contains(&choose_target(rest[n - 1])));
    }
}

#[test]
fn matching_pair_uses_live_control_and_the_target_controller_chooses() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &MATCHING_PAIR)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let chooser = player.other();
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        let first = put(&mut game, chooser, "Bear Cub", Zone::Battlefield);
        let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let announcement = Action::AnnounceCast { card: spell };
        reject(&mut game, announcement.clone());

        let second_ref = game.object_ref(second);
        game.record_control(second_ref, chooser, None);
        let wrong_controller = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let unchosen = put(&mut game, chooser, "Bear Cub", Zone::Battlefield);
        act(&mut game, announcement);
        reject(&mut game, choose_target(wrong_controller));
        act(&mut game, choose_target(first));
        reject(&mut game, choose_target(first));
        reject(&mut game, choose_target(wrong_controller));
        act(&mut game, choose_target(second));
        pay(&mut game);
        attempt_resolution(&mut game);
        assert_eq!(game.actor(), Some(chooser));
        let choice = game.observe(chooser).effect_choice.unwrap();
        assert!(!choice.optional);
        assert_eq!(choice.candidates, [game.object_ref(first), second_ref]);
        let invalid = game.object_ref(unchosen);
        reject(&mut game, Action::Sacrifice { object: invalid });
        let sacrifice = Action::Sacrifice { object: second_ref };
        assert_eq!(
            game.apply(player, sacrifice.clone()),
            Err(Error::WrongActor)
        );
        let before = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == sacrifice)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(chooser, game.revision(), index)
            .unwrap();
        act(&mut game, sacrifice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(first).zone, Zone::Battlefield);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        assert_eq!(game.object_view(unchosen).zone, Zone::Battlefield);
        game.restore(&before).unwrap();
        assert_eq!(game.actor(), Some(chooser));
        assert_eq!(game.snapshot(), before);
    }
}

#[test]
fn split_control_fizzles_but_a_missing_or_hexproof_target_leaves_a_choice() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &MATCHING_PAIR)]);
    let player = Player::P0;
    let chooser = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let first = put(&mut game, chooser, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, chooser, "Bear Cub", Zone::Battlefield);
    let first_ref = game.object_ref(first);
    let second_ref = game.object_ref(second);
    announce(
        &mut game,
        spell,
        &[Target::Card(first), Target::Card(second)],
    );

    let mut split = game.clone();
    split.record_control(second_ref, player, None);
    settle(&mut split);
    assert_eq!(split.object_view(first).zone, Zone::Battlefield);
    assert_eq!(split.object_view(second).zone, Zone::Battlefield);

    let mut moved = game.clone();
    moved.move_object(second, Zone::Exile);
    moved.move_object(second, Zone::Battlefield);
    let mut shielded = game.clone();
    shielded.state.objects[second as usize].gained_keywords = Keywords::HEXPROOF;
    let mut protected = game.clone();
    protected.state.objects[second as usize].gained_keywords = Keywords::CANT_BE_SACRIFICED;
    for mut branch in [moved, shielded, protected] {
        attempt_resolution(&mut branch);
        assert_eq!(branch.actor(), Some(chooser));
        let effect = branch.observe(chooser).effect_choice.unwrap();
        assert_eq!(effect.candidates, [first_ref]);
        assert!(!effect.optional);
        let object = branch.object_ref(second);
        reject(&mut branch, Action::Sacrifice { object });
        act(&mut branch, Action::Sacrifice { object: first_ref });
        assert_eq!(branch.object_view(first).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(second).zone, Zone::Battlefield);
    }

    game.state.objects[first as usize].gained_keywords = Keywords::CANT_BE_SACRIFICED;
    game.state.objects[second as usize].gained_keywords = Keywords::CANT_BE_SACRIFICED;
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
}
