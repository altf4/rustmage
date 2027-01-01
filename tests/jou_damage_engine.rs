//! Rules of combat and prevention supplied by permanents and resolved spells.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn expire(game: &mut Game) {
    let turn = game.state.turn;
    game.state.step = Step::End;
    game.give_priority();
    passes(game);
    assert_ne!(game.state.turn, turn);
}

fn activate(game: &mut Game, card: CardId, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(id) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    pay(game);
    settle(game);
}

const EVADE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        &[Instruction::GrantSelfAbility(
            SelfGrantedAbilityKind::Intimidate,
        )],
    )],
    ..CardRules::EMPTY
};
const EVADE_TARGET: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::GrantTargetSelfAbilityUntilEndOfTurn(
            SelfGrantedAbilityKind::Intimidate,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn temporary_intimidate_uses_live_colors_and_is_removed_by_ability_loss_or_cleanup() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &EVADE), (Card::Shock, &EVADE_TARGET)]);
    for granted_by_spell in [true, false] {
        let p = Player::P1;
        let mut game = scenario(p);
        let attacker = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let green = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let red = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut game, p.other(), "Ornithopter", Zone::Battlefield);
        if granted_by_spell {
            let spell = put(&mut game, p, "Shock", Zone::Hand);
            cast(&mut game, spell, Some(Target::Card(attacker)));
            settle(&mut game);
        } else {
            activate(&mut game, attacker, None);
        }
        let mut expired = game.clone();
        expire(&mut expired);
        assert!(expired.observe(p).self_granted_abilities.is_none());
        attack(&mut game, &[attacker]);
        passes(&mut game);
        assert_eq!(game.state.pending, Pending::Blockers);
        let block = |blocker| Action::Block { attacker, blocker };
        reject(&mut game, block(red));
        act(&mut game.clone(), block(green));
        act(&mut game.clone(), block(artifact));
        game.set_color_effects(&[attacker], colors::RED, AnimationDuration::EndOfTurn);
        reject(&mut game, block(green));
        act(&mut game.clone(), block(red));
        game.remove_abilities_exact(
            &[game.object_ref(attacker)],
            game.object_ref(red),
            p.other(),
            AnimationDuration::EndOfTurn,
        );
        act(&mut game, block(green));
    }
}
