//! Keeping creatures is a public, optional selection before one forced sacrifice event.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn branch(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let ix = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut other = scenario(Q);
    other.restore(&before).unwrap();
    other
        .apply_index(other.actor().unwrap(), other.revision(), ix)
        .unwrap();
    assert_eq!(before, g.snapshot());
    act(g, action);
    assert_eq!(other.snapshot(), g.snapshot());
}

const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SacrificeCreaturesExceptUpTo {
            players: PlayerSet::Opponent,
            maximum: 2,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn keep_choices_allow_zero_one_or_two_and_exclude_unaffected_objects() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SWEEP)]);
    for caster in [P, Q] {
        let actor = caster.other();
        let mut g = scenario(caster);
        let src = put(&mut g, caster, "Grizzly Bears", Zone::Battlefield);
        let land = put(&mut g, actor, "Island", Zone::Battlefield);
        let creatures = ["Slippery Bogle", "Bear Cub", "Hill Giant"]
            .map(|n| put(&mut g, actor, n, Zone::Battlefield));
        let card = spawn(&mut g, caster, spell, Zone::Hand);
        cast(&mut g, card, None);
        passes(&mut g);
        assert_eq!(g.actor(), Some(actor));
        let menu = g.observe(caster).effect_choice.unwrap();
        assert!(menu.optional);
        assert_eq!(menu.required[actor.index()], 2);
        assert_eq!(menu.candidates, creatures.map(|id| g.object_ref(id)));
        for id in [src, land] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseEffectObject { object })
        }
        let mut stale = g.object_ref(creatures[0]);
        stale.generation += 1;
        reject(&mut g, Action::ChooseEffectObject { object: stale });
        for keep in 0..=2 {
            let mut trial = g.clone();
            for &id in &creatures[..keep] {
                let object = g.object_ref(id);
                branch(&mut trial, Action::ChooseEffectObject { object });
                if trial.actor() == Some(actor) {
                    reject(&mut trial, Action::ChooseEffectObject { object });
                    assert_eq!(
                        trial.observe(caster).effect_choice.unwrap().selected[actor.index()],
                        [object]
                    );
                    assert!(creatures.iter().all(|&id| trial.on_battlefield(id)));
                }
            }
            if keep < 2 {
                branch(&mut trial, Action::FinishEffectChoice)
            }
            settle(&mut trial);
            for (i, &id) in creatures.iter().enumerate() {
                assert_eq!(
                    trial.object_view(id).zone,
                    if i < keep {
                        Zone::Battlefield
                    } else {
                        Zone::Graveyard
                    }
                )
            }
            assert!(trial.on_battlefield(src) && trial.on_battlefield(land));
        }
    }
}

#[test]
fn no_keep_is_legal_even_under_the_limit_and_sacrifice_prohibitions_still_apply() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SWEEP)]);
    for protected in [false, true] {
        let mut g = scenario(P);
        let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        if protected {
            let walker = put(&mut g, Q, "Tamiyo, Collector of Tales", Zone::Battlefield);
            g.add_counter(walker, CounterKind::Loyalty, 5);
        }
        let card = spawn(&mut g, P, spell, Zone::Hand);
        cast(&mut g, card, None);
        passes(&mut g);
        assert_eq!(g.actor(), Some(Q));
        assert_eq!(g.observe(Q).effect_choice.unwrap().required, [0, 1]);
        act(&mut g, Action::FinishEffectChoice);
        settle(&mut g);
        assert_eq!(g.on_battlefield(bear), protected);
    }
}

#[test]
fn sacrifices_see_each_other_leave_together() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SWEEP)]);
    let mut g = scenario(P);
    put(&mut g, Q, "Cruel Celebrant", Zone::Battlefield);
    put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = spawn(&mut g, P, spell, Zone::Hand);
    cast(&mut g, card, None);
    passes(&mut g);
    act(&mut g, Action::FinishEffectChoice);
    while g
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PutTrigger { .. }))
    {
        choose(&mut g, |action| matches!(action, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 18);
    assert_eq!(g.state.players[Q.index()].life, 22);
}
