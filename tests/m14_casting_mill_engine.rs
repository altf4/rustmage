//! A single free cast of a physical card from the immediately preceding mill.
use crate::{forks::branch, passes, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

const MILL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::mill(PlayerSet::Targeted, 5),
            Instruction::CastOneMilledSpellFree {
                spell_kinds: INSTANT_OR_SORCERY,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const GUARDED: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(1)]),
    extras: &CardExtras {
        self_cast_guard: StepGuard::YourCombatPhase,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &MILL),
        (Card::from_name("Think Twice").unwrap(), &GUARDED),
    ])
}

fn mill(g: &mut Game) {
    let parent = put(g, P, "Opt", Zone::Hand);
    cast(g, parent, Some(Target::Player(Q)));
    passes(g);
    assert_eq!(g.state.pending, Pending::ResolutionCasts { player: P });
}

fn immediate(object: ObjectRef, face: CastFace) -> Action {
    Action::CastExiledDuringResolution { object, face }
}

fn commit(g: &mut Game, origin: Zone) {
    if g.state.announcing.is_some() {
        pay(g);
    }
    let spell = g.state.stack.last().unwrap();
    assert_eq!(spell.controller, P);
    let cast = spell.cast.unwrap();
    assert_eq!(cast.method, CastMethod::Free);
    assert_eq!(cast.origin, origin);
    assert_eq!(
        g.observe(P).resolution_free_casts.unwrap().casts_remaining,
        Some(0)
    );
}

#[test]
fn one_foreign_spell_can_use_only_the_exact_public_mill_batch() {
    let _rules = rules();
    for destination in [Zone::Graveyard, Zone::Exile] {
        let mut g = scenario(P);
        g.state.step = Step::Upkeep;
        if destination == Zone::Exile {
            put(&mut g, Q, "Rest in Peace", Zone::Battlefield);
        }
        let previous = put(&mut g, Q, "Divination", destination);
        let [below, land, creature, guarded, adventure, draw] = [
            "Shock",
            "Forest",
            "Bear Cub",
            "Think Twice",
            "Bonecrusher Giant",
            "Divination",
        ]
        .map(|name| put(&mut g, Q, name, Zone::Library));
        let before = g.object_ref(draw);
        mill(&mut g);
        let batch = [draw, adventure, guarded, creature, land].map(|id| g.object_ref(id));
        for viewer in [P, Q] {
            let offer = g.observe(viewer).resolution_free_casts.unwrap();
            assert_eq!(offer.remaining, batch);
            assert_eq!(offer.casts_remaining, Some(1));
            assert_eq!(offer.spell_kinds, INSTANT_OR_SORCERY);
        }
        assert_eq!(g.object_view(below).zone, Zone::Library);
        assert_eq!(g.object_view(draw).zone, destination);
        for object in [
            before,
            g.object_ref(previous),
            g.object_ref(below),
            batch[1],
            batch[2],
            batch[3],
            batch[4],
        ] {
            reject(&mut g, immediate(object, CastFace::Normal));
        }
        let normal = immediate(batch[0], CastFace::Normal);
        let stomp = immediate(batch[1], CastFace::Adventure);
        let mut decline = g.clone();
        branch(&mut decline, Action::FinishResolutionCasts);
        reject(&mut decline, normal.clone());
        assert_eq!(decline.object_ref(draw), batch[0]);
        let mut stale = g.clone();
        stale.move_object(draw, Zone::Hand);
        stale.move_object(draw, destination);
        reject(&mut stale, normal.clone());
        let fresh = stale.object_ref(draw);
        reject(&mut stale, immediate(fresh, CastFace::Normal));
        let mut silenced = g.clone();
        silenced.state.spell_allowance_until_cleanup[0] = Some(0);
        reject(&mut silenced, normal.clone());
        reject(&mut silenced, stomp.clone());
        let mut alternate = g.clone();
        branch(&mut alternate, stomp.clone());
        branch(
            &mut alternate,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        commit(&mut alternate, destination);
        reject(&mut alternate, normal.clone());
        branch(&mut alternate, Action::FinishResolutionCasts);
        settle(&mut alternate);
        assert_eq!(alternate.state.players[1].life, 18);
        assert_eq!(alternate.object_view(adventure).zone, Zone::Exile);
        g.grant_next_sorcery_flash(P);
        g.state.players[0].mana = [0; 6];
        branch(&mut g, normal);
        commit(&mut g, destination);
        assert!(g.observe(P).players[0].turn_cast_grants.is_none());
        assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
        reject(&mut g, stomp);
        branch(&mut g, Action::FinishResolutionCasts);
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
        assert_eq!(g.object_view(draw).owner, Q);
        assert_eq!(g.object_view(draw).zone, destination);
    }
}

#[test]
fn free_milled_spell_fixes_x_and_keeps_both_optional_and_mandatory_costs() {
    let _rules = rules();
    let mut g = scenario(P);
    let [wind, bolt, rites] = ["Windstorm", "Burst Lightning", "Village Rites"]
        .map(|name| put(&mut g, Q, name, Zone::Library));
    mill(&mut g);
    let normal = |id| immediate(g.object_ref(id), CastFace::Normal);
    let [wind, bolt, rites] = [wind, bolt, rites].map(normal);
    let mut zero = g.clone();
    branch(&mut zero, wind);
    reject(&mut zero, Action::ChooseX { value: 2 });
    commit(&mut zero, Zone::Graveyard);
    assert_eq!(zero.state.stack.last().unwrap().x, Some(0));
    let mut kicked = g.clone();
    branch(&mut kicked, bolt);
    branch(&mut kicked, Action::ChooseKicker { pay: true });
    branch(
        &mut kicked,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    reject(&mut kicked, Action::PayCosts { payment: [0; 6] });
    commit(&mut kicked, Zone::Graveyard);
    assert_eq!(
        kicked
            .state
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .payment
            .iter()
            .sum::<u32>(),
        4
    );
    branch(&mut kicked, Action::FinishResolutionCasts);
    settle(&mut kicked);
    assert_eq!(kicked.state.players[1].life, 16);
    reject(&mut g, rites.clone());
    let cub = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let object = g.object_ref(cub);
    branch(&mut g, rites);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    commit(&mut g, Zone::Graveyard);
    assert_eq!(g.object_view(cub).zone, Zone::Graveyard);
    branch(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}

#[test]
fn public_mill_offers_index_hidden_replacements_once_and_retain_batch_order() {
    let _rules = rules();
    for n in [4usize, 40, 171] {
        let mut g = scenario(P);
        put(&mut g, Q, "Divination", Zone::Library);
        mill(&mut g);
        let mut batch = Vec::new();
        let mut public = Vec::new();
        for _ in 0..n {
            for zone in [Zone::Exile, Zone::Graveyard] {
                let id = put(&mut g, Q, "Shock", zone);
                let reference = g.object_ref(id);
                batch.push(reference);
                public.push(reference);
            }
            let hidden = put(&mut g, Q, "Shock", Zone::Exile);
            let hidden = g.object_ref(hidden);
            g.remember_face_down_exile(hidden, 0, None);
            batch.push(hidden);
        }
        g.state.resolving.as_mut().unwrap().milled = batch.into();
        g.finish_resolution_free_casts();
        let meter = g.clone();
        Game::limit_next_legality_check(32 * n);
        assert_eq!(
            meter.check_work(|| g.offer_milled_spell_free(P, INSTANT_OR_SORCERY)),
            Some(true)
        );
        for viewer in [P, Q] {
            assert_eq!(
                g.observe(viewer).resolution_free_casts.unwrap().remaining,
                public
            );
        }
    }
}
