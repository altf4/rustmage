use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const INVITE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseNumberEachPlayerSacrificesCreatures {
            minimum: 0,
            maximum: 13,
        }],
    ),
    ..CardRules::EMPTY
};
const TIDE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ReturnNonlandsExceptEachPlayersChoice,
            Instruction::If {
                guard: StepGuard::OpponentHasMoreCardsInHand,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

fn resolve_to_choice(g: &mut Game, p: Player, spell: Card) {
    let s = spawn(g, p, spell, Zone::Hand);
    if g.actor() != Some(p) {
        act(g, Action::Pass);
    }
    cast(g, s, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
}
#[test]
fn sacrifices_use_public_apnap_choices_and_commit_one_batch_even_for_number_thirteen() {
    let _rules = fixture_rules::activate(&[(Card::GiantGrowth, &INVITE)]);
    for active in [Player::P0, Player::P1] {
        let caster = active.other();
        let mut g = scenario(active);
        let [a, b, c] = [active, active, caster]
            .map(|p| spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield));
        let lock = g.object_ref(b);
        g.grant_keyword_effects(&[b], lock, Keywords::CANT_BE_SACRIFICED);
        resolve_to_choice(&mut g, caster, Card::GiantGrowth);
        assert_eq!(
            g.legal_actions(),
            std::iter::once(Action::Concede)
                .chain((0..=13).map(|value| Action::ChooseSacrificeNumber { value }))
                .collect::<Vec<_>>()
        );
        check_numeric_proposal(&g, Action::ChooseSacrificeNumber { value: 13 }, true);
        check_numeric_proposal(&g, Action::ChooseSacrificeNumber { value: 14 }, false);
        reject(&mut g, Action::ChooseSacrificeNumber { value: 14 });
        let saved = g.snapshot();
        let mut zero = g.clone();
        act(&mut zero, Action::ChooseSacrificeNumber { value: 0 });
        settle(&mut zero);
        assert!([a, b, c].into_iter().all(|id| zero.on_battlefield(id)));
        let high = Action::ChooseSacrificeNumber { value: 13 };
        let index = g.legal_actions().iter().position(|x| x == &high).unwrap();
        let mut branch = g.clone();
        branch.restore(&saved).unwrap();
        branch
            .apply_index(caster, branch.revision(), index)
            .unwrap();
        act(&mut g, high);
        assert_eq!(g.snapshot(), branch.snapshot());
        assert_eq!(g.actor(), Some(active));
        reject(&mut g, Action::Sacrifice { object: lock });
        let chosen = g.object_ref(a);
        act(&mut g, Action::Sacrifice { object: chosen });
        assert_eq!(g.actor(), Some(caster));
        for viewer in [active, caster] {
            let v = g.observe(viewer).effect_choice.unwrap();
            assert_eq!(v.selected[active.index()], [chosen]);
            assert_eq!(v.required, [1, 1]);
        }
        assert!(g.on_battlefield(a));
        let other = g.object_ref(c);
        act(&mut g, Action::Sacrifice { object: other });
        settle(&mut g);
        assert!(g.on_battlefield(b));
        assert_eq!(g.object_view(a).zone, Zone::Graveyard);
        assert_eq!(g.object_view(c).zone, Zone::Graveyard);
    }
}

#[test]
fn mandatory_nonland_choices_are_public_and_draw_compares_hands_after_actual_returns() {
    let _rules = fixture_rules::activate(&[(Card::GiantGrowth, &TIDE)]);
    let p = Player::P1;
    for extra in [false, true] {
        let mut g = scenario(p);
        let kept = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        let kept_other = spawn(&mut g, p.other(), Card::GoblinPiker, Zone::Battlefield);
        let owned = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
        g.record_control(g.object_ref(owned), p, None);
        let land = spawn(&mut g, p, Card::Forest, Zone::Battlefield);
        if !extra {
            spawn(&mut g, p, Card::Forest, Zone::Hand);
        }
        resolve_to_choice(&mut g, p, Card::GiantGrowth);
        let choice = |object| Action::ChooseEffectObject { object };
        let l = g.object_ref(land);
        let k = g.object_ref(kept);
        let o = g.object_ref(kept_other);
        reject(&mut g, choice(l));
        reject(&mut g, choice(o));
        reject(&mut g, Action::FinishEffectChoice);
        act(&mut g, choice(k));
        assert_eq!(
            g.observe(p.other()).effect_choice.unwrap().selected[p.index()],
            [k]
        );
        assert!(g.on_battlefield(owned));
        act(&mut g, choice(o));
        settle(&mut g);
        assert_eq!(g.object_view(owned).zone, Zone::Hand);
        assert_eq!(g.object_view(owned).owner, p.other());
        assert!(
            [kept, kept_other, land]
                .into_iter()
                .all(|id| g.on_battlefield(id))
        );
        assert_eq!(g.hand_count(p), 1);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            u64::from(extra)
        );
    }
}
