use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const AID: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberAnyPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 1,
                    artifact_enchantment_or_token: false,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::PreventCombatDamageFromRememberedPermanents,
        ],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, source: CardId) {
    let action = game
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(*action,
                Action::Activate { card, ability: 0, .. }
                    | Action::AnnounceActivate { card, ability: 0, .. }
                    if card == source)
        })
        .expect("legal activation of the exact source");
    act(game, action);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn fight_through_combat(game: &mut Game, attackers: &[CardId]) {
    for _ in 0..12 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(game, Action::Pass);
    }
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    for _ in 0..32 {
        if game.state.step == Step::Main2 && game.state.pending == Pending::Priority {
            return;
        }
        if game.legal_actions().contains(&Action::FinishBlockers) {
            act(game, Action::FinishBlockers);
        } else {
            act(game, Action::Pass);
        }
    }
    panic!("combat did not reach the second main phase");
}

#[test]
fn untargeted_combat_prevention_uses_the_chosen_exact_dealer_until_cleanup() {
    let fixture = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &AID)]);
    let caster = Player::P0;
    let enemy = caster.other();
    let mut game = scenario(enemy);
    let aid = spawn(&mut game, caster, fixture, Zone::Battlefield);
    let dealer = put(&mut game, enemy, "Carnage Tyrant", Zone::Battlefield);
    let other_dealer = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
    put(
        &mut game,
        enemy,
        "Samut, Voice of Dissent",
        Zone::Battlefield,
    );
    let forest = put(&mut game, enemy, "Forest", Zone::Battlefield);
    let victim = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
    let bite = put(&mut game, enemy, "Rabid Bite", Zone::Hand);
    let blink = put(&mut game, enemy, "Cloudshift", Zone::Hand);

    act(&mut game, Action::Pass);
    activate(&mut game, aid);
    assert_eq!(game.object_view(aid).zone, Zone::Graveyard);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(caster));
    let forest = game.object_ref(forest);
    reject(&mut game, Action::ChooseEffectObject { object: forest });
    let original = game.object_ref(dealer);
    act(&mut game, Action::ChooseEffectObject { object: original });
    settle(&mut game);

    announce(
        &mut game,
        bite,
        &[Target::Card(dealer), Target::Card(victim)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    let mut new_incarnation = game.clone();
    cast(&mut new_incarnation, blink, Some(Target::Card(dealer)));
    settle(&mut new_incarnation);
    assert_ne!(new_incarnation.object_ref(dealer), original);

    fight_through_combat(&mut game, &[dealer, other_dealer]);
    fight_through_combat(&mut new_incarnation, &[dealer, other_dealer]);
    assert_eq!(game.state.players[caster.index()].life, 18);
    assert_eq!(new_incarnation.state.players[caster.index()].life, 11);
}

const MASTER_OF_METAL: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(-8),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[Instruction::GainControlOfTargetPlayersPermanents { kinds: 1 | 16 }],
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn targeted_opponent_control_takes_one_live_union_with_linear_batch_work() {
    let walker = Card::from_name("Karn, Scion of Urza").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &MASTER_OF_METAL)]);
    let caster = Player::P0;
    let enemy = caster.other();
    for width in [12, 48] {
        let mut game = scenario(caster);
        let source = spawn(&mut game, caster, walker, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 8);
        let temporary = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
        let treason = put(&mut game, caster, "Act of Treason", Zone::Hand);
        let enemy_land = put(&mut game, enemy, "Island", Zone::Battlefield);
        let own_creature = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
        let mut cohort = vec![put(&mut game, enemy, "Carnage Tyrant", Zone::Battlefield)];
        for index in 1..width {
            let name = [
                "Mind Stone",
                "Gingerbrute",
                "Grizzly Bears",
                "High-Speed Hoverbike",
            ][index % 4];
            cohort.push(put(&mut game, enemy, name, Zone::Battlefield));
        }
        cast(&mut game, treason, Some(Target::Card(temporary)));
        settle(&mut game);
        assert_eq!(game.object_view(temporary).controller, caster);

        activate(&mut game, source);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(caster),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(enemy),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        Game::take_control_batch_rows();
        pass_pair(&mut game);
        let rows = Game::take_control_batch_rows();

        for &id in &cohort {
            assert_eq!(game.object_view(id).controller, caster);
        }
        assert_eq!(game.object_view(enemy_land).controller, enemy);
        assert_eq!(game.object_view(own_creature).controller, caster);
        assert_eq!(game.object_view(temporary).controller, caster);
        assert_eq!(
            game.state.controls.as_ref().unwrap().effects.len(),
            width + 1
        );

        let turn = game.state.turn;
        for _ in 0..40 {
            if game.state.turn != turn && game.state.step == Step::Main1 {
                break;
            }
            let action = if game.state.pending == Pending::Attackers {
                Action::FinishAttackers
            } else {
                Action::Pass
            };
            act(&mut game, action);
        }
        assert_eq!(game.state.active, enemy);
        assert_eq!(game.object_view(temporary).controller, enemy);
        for id in cohort {
            assert_eq!(game.object_view(id).controller, caster);
        }
        assert!(
            rows <= 16 * (width + 1) + 64,
            "{width} recipients: {rows} control rows"
        );
    }
}
