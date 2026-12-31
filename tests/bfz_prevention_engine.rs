use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

#[path = "support/bfz_prevention.rs"]
mod prevention;
use prevention::{COLORLESS_DAMAGE, FOCUS};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    settle(game);
}

#[test]
fn combat_prevention_tracks_the_target_players_creatures_at_damage_time() {
    const FISSURE: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::OPPONENT),
            &[
                Instruction::PreventCombatDamageFromCreaturesControlledByThisTurn(
                    PlayerSet::Targeted,
                ),
            ],
        ),
        ..CardRules::EMPTY
    };
    const BRAWLER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            one(TargetRule::Any),
            &[Instruction::damage(1)],
        )],
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let creature = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &FISSURE), (creature, &BRAWLER)]);
    for player in [Player::P0, Player::P1] {
        let enemy = player.other();
        let mut game = scenario(player);
        let stolen = spawn(&mut game, enemy, creature, Zone::Battlefield);
        let blocker = spawn(&mut game, enemy, creature, Zone::Battlefield);
        let effect = spawn(&mut game, player, spell, Zone::Hand);
        let takeover = put(&mut game, player, "Act of Treason", Zone::Hand);
        cast(&mut game, effect, Some(Target::Player(enemy)));
        settle(&mut game);
        assert_eq!(game.object_view(effect).zone, Zone::Graveyard);
        assert!(matches!(
            game.observe(enemy).creature_damage_shields[0].scope,
            CreatureDamageShieldScope::CombatFromCreaturesControlledBy(owner) if owner == enemy
        ));

        cast(&mut game, takeover, Some(Target::Card(stolen)));
        settle(&mut game);
        assert_eq!(game.object_view(stolen).controller, player);
        act(&mut game, Action::Pass);
        activate(&mut game, blocker, 0, Some(Target::Player(player)));
        assert_eq!(game.state.players[player.index()].life, 19);

        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: stolen });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        act(
            &mut game,
            Action::Block {
                attacker: stolen,
                blocker,
            },
        );
        act(&mut game, Action::FinishBlockers);
        pass_pair(&mut game);
        assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
        assert_eq!(game.object_view(stolen).zone, Zone::Battlefield);
        assert_eq!(game.object_view(stolen).damage, 0);
    }
}

#[test]
fn colorless_prevention_tracks_exact_recipient_and_source_last_known_color() {
    const DEALER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[
            ActivatedAbility::untargeted(
                ActivationCost::ZERO,
                &[Instruction::SetColors {
                    subject: Subject::Source,
                    colors: ColorValue::Fixed(0),
                    duration: AnimationDuration::EndOfTurn,
                }],
            ),
            ActivatedAbility::battlefield(
                ActivationCost::ZERO.with_self_sacrifice(),
                one(TargetRule::CREATURE),
                &[Instruction::damage(2)],
            ),
        ],
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let archer = Card::from_name("Firebrand Archer").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &FOCUS), (archer, &DEALER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let protected = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    let unprotected = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    let source = spawn(&mut game, player, archer, Zone::Battlefield);
    let effect = spawn(&mut game, player, opt, Zone::Hand);
    let blink = put(&mut game, player, "Momentary Blink", Zone::Hand);
    cast(&mut game, effect, Some(Target::Card(protected)));
    settle(&mut game);
    assert_eq!(stats(&game, protected), (2, 7));
    let saved = game.snapshot();

    activate(&mut game, source, 1, Some(Target::Card(protected)));
    assert_eq!(game.object_view(protected).damage, 2);
    game.restore(&saved).unwrap();

    activate(&mut game, source, 0, None);
    assert_eq!(game.object_view(source).colors, 0);
    activate(&mut game, source, 1, Some(Target::Card(protected)));
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_ne!(game.object_view(source).colors, 0);
    assert_eq!(game.object_view(protected).damage, 0);
    game.restore(&saved).unwrap();

    activate(&mut game, source, 0, None);
    activate(&mut game, source, 1, Some(Target::Card(unprotected)));
    assert_eq!(game.object_view(unprotected).damage, 2);
    game.restore(&saved).unwrap();

    let old = game.object_ref(protected);
    cast(&mut game, blink, Some(Target::Card(protected)));
    settle(&mut game);
    assert_ne!(game.object_ref(protected), old);
    activate(&mut game, source, 0, None);
    activate(&mut game, source, 1, Some(Target::Card(protected)));
    assert_eq!(game.object_view(protected).damage, 2);
}

#[test]
fn colorless_prevention_expires_and_respects_prevention_prohibition() {
    const NO_PREVENTION: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::DamageCannotBePreventedThisTurn],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let consider = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[
        (opt, &FOCUS),
        (consider, &NO_PREVENTION),
        (Card::Shock, &COLORLESS_DAMAGE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    let shield = spawn(&mut game, player, opt, Zone::Hand);
    let prohibition = spawn(&mut game, player, consider, Zone::Hand);
    let damage = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, shield, Some(Target::Card(creature)));
    settle(&mut game);
    let saved = game.snapshot();

    cast(&mut game, damage, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).damage, 0);
    game.restore(&saved).unwrap();

    cast(&mut game, prohibition, None);
    settle(&mut game);
    cast(&mut game, damage, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).damage, 2);
    game.restore(&saved).unwrap();

    game.finish_cleanup();
    assert!(game.observe(player).creature_damage_shields.is_empty());
}
