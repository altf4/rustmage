//! Public APNAP choices followed by one simultaneous sacrifice event.
use crate::{flows, forks::branch, passes, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const TYPES: u16 = ARTIFACT_KIND | CREATURE_KIND | ENCHANTMENT_KIND | LAND_KIND | PLANESWALKER_KIND;
const DISTINCT: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::SacrificeDistinctCardTypes(TYPES),
    amount: AmountValue::Fixed(5),
    players: PlayerSet::Each,
    filter: SacrificeFilter {
        kinds: TYPES,
        ..SacrificeFilter::ANY
    },
    optional_skip: None,
};
const RELEASE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[DISTINCT]),
    ..CardRules::EMPTY
};

fn sacrifice(g: &Game, card: CardId) -> Action {
    Action::Sacrifice {
        object: g.object_ref(card),
    }
}

#[test]
fn distinct_sacrifice_candidates_share_one_prohibition_scan_per_choice() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &RELEASE)]);
    for width in [16, 64] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Divination", Zone::Hand);
        let creature = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let artifacts: Vec<_> = (0..width)
            .map(|_| put(&mut g, P, "Ornithopter", Zone::Battlefield))
            .collect();
        cast(&mut g, spell, None);
        passes(&mut g);
        for selected in [false, true] {
            assert_eq!(g.state.pending, Pending::EffectChoice { player: P });
            Game::take_sacrifice_prohibition_provider_rows();
            let menu = g.legal_actions();
            let rows = Game::take_sacrifice_prohibition_provider_rows();
            assert!(
                rows <= 2 * g.state.objects.len(),
                "{rows} provider rows for {width} artifact creatures, selected={selected}"
            );
            let expected: Vec<_> = (!selected)
                .then_some(creature)
                .into_iter()
                .chain(artifacts.iter().copied())
                .map(|id| sacrifice(&g, id))
                .collect();
            let actual: Vec<_> = menu
                .into_iter()
                .filter(|choice| matches!(choice, Action::Sacrifice { .. }))
                .collect();
            assert_eq!(actual, expected);
            branch(&mut g, expected[0].clone());
        }
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(g.object_view(artifacts[0]).zone, Zone::Graveyard);
        assert!(artifacts[1..].iter().all(|&id| g.on_battlefield(id)));
    }
}

const RENOUNCE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::sacrifice_multicolored(PlayerSet::Each, 1)],
    ),
    ..CardRules::EMPTY
};

fn pick(g: &mut Game, id: CardId) {
    let choice = sacrifice(g, id);
    branch(g, choice);
}

fn cannot_pick(g: &mut Game, id: CardId) {
    let choice = sacrifice(g, id);
    reject(g, choice);
}

#[test]
fn multicolored_uses_live_colors_and_active_player_first_with_public_sacrifices() {
    let _rules = fixture_rules::activate(&[(Card::GiantGrowth, &RENOUNCE)]);
    for active in [P, Q] {
        let caster = active.other();
        let mut g = scenario(active);
        let spell = spawn(&mut g, caster, Card::GiantGrowth, Zone::Hand);
        let hybrid = put(&mut g, active, "Slippery Bogle", Zone::Battlefield);
        let land = put(&mut g, active, "Forest", Zone::Battlefield);
        let mono = put(&mut g, active, "Tithe Drinker", Zone::Battlefield);
        let locked = put(&mut g, active, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, caster, "Cruel Celebrant", Zone::Battlefield);
        g.set_color_effects(&[land, locked], 0b10110, AnimationDuration::EndOfTurn);
        g.set_color_effects(&[mono], 0b00010, AnimationDuration::EndOfTurn);
        g.grant_keyword_effects(
            &[locked],
            g.object_ref(locked),
            Keywords::CANT_BE_SACRIFICED,
        );
        act(&mut g, Action::Pass);
        cast(&mut g, spell, None);
        passes(&mut g);
        assert_eq!(g.actor(), Some(active));
        assert_eq!(
            g.observe(caster).effect_choice.unwrap().candidates,
            [g.object_ref(hybrid), g.object_ref(land)]
        );
        for id in [locked, mono, other] {
            cannot_pick(&mut g, id);
        }
        reject(&mut g, Action::FinishEffectChoice);
        reject(&mut g, Action::DeclineEffectPayment);
        let mut alt = g.clone();
        pick(&mut alt, land);
        pick(&mut alt, other);
        assert_eq!(alt.object_view(land).zone, Zone::Graveyard);
        assert!(alt.on_battlefield(hybrid));

        let chosen = g.object_ref(hybrid);
        pick(&mut g, hybrid);
        assert_eq!(g.actor(), Some(caster));
        assert_eq!(g.object_ref(hybrid), chosen);
        assert!(g.on_battlefield(hybrid));
        assert_eq!(
            g.state.players[active.index()].permanents_sacrificed_this_turn,
            0
        );
        for viewer in [P, Q] {
            let menu = g.observe(viewer).effect_choice.unwrap();
            assert!(!menu.optional);
            assert_eq!(menu.required, [1, 1]);
            assert_eq!(menu.selected[active.index()], [chosen]);
            assert_eq!(menu.candidates, [g.object_ref(other)]);
        }
        pick(&mut g, other);
        settle(&mut g);
        for id in [other, hybrid] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        for player in [P, Q] {
            assert_eq!(
                g.state.players[player.index()].permanents_sacrificed_this_turn,
                1
            );
        }
        assert_eq!(g.state.players[caster.index()].life, 21);
        assert_eq!(g.state.players[active.index()].life, 19);
    }
}

#[test]
fn multicolored_skips_empty_and_protected_players_and_records_replaced_sacrifices() {
    let _rules = fixture_rules::activate(&[(Card::GiantGrowth, &RENOUNCE)]);
    let mut g = scenario(P);
    let spell = spawn(&mut g, P, Card::GiantGrowth, Zone::Hand);
    put(&mut g, P, "Rest in Peace", Zone::Battlefield);
    let mut empty = g.clone();
    cast(&mut empty, spell, None);
    settle(&mut empty);
    assert_eq!(
        empty.state.players[P.index()].permanents_sacrificed_this_turn,
        0
    );

    let victim = put(&mut g, Q, "Cruel Celebrant", Zone::Battlefield);
    let mut protected = g.clone();
    let walker = put(
        &mut protected,
        Q,
        "Tamiyo, Collector of Tales",
        Zone::Battlefield,
    );
    protected.add_counter(walker, CounterKind::Loyalty, 5);
    cast(&mut protected, spell, None);
    settle(&mut protected);
    assert!(protected.on_battlefield(walker) && protected.on_battlefield(victim));
    cast(&mut g, spell, None);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.observe(P).effect_choice.unwrap().required, [0, 1]);
    pick(&mut g, victim);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    assert_eq!(
        g.state.players[Q.index()].permanents_sacrificed_this_turn,
        1
    );
    assert_eq!(g.state.players[P.index()].life, 20);
}

const TAKE_AND_SACRIFICE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::PERMANENT)),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::sacrifice_distinct_types(PlayerSet::Each, TYPES),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn distinct_sacrifices_reassign_overlaps_after_theft_and_depart_as_one_batch() {
    assert_eq!(
        DISTINCT,
        Instruction::sacrifice_distinct_types(PlayerSet::Each, TYPES)
    );
    let _rules = fixture_rules::activate(&[(Card::Divination, &TAKE_AND_SACRIFICE)]);
    let mut g = scenario(P);
    let spell = spawn(&mut g, P, Card::Divination, Zone::Hand);
    let stolen = put(&mut g, Q, "Darksteel Citadel", Zone::Battlefield);
    g.state.objects[stolen as usize].tapped = true;
    let artifact = put(&mut g, P, "Ornithopter", Zone::Battlefield);
    let creature = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enchantment = put(&mut g, P, "Glorious Anthem", Zone::Battlefield);
    let walker = put(&mut g, P, "Tamiyo, Collector of Tales", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let land = put(&mut g, P, "Island", Zone::Battlefield);
    let dying = put(&mut g, Q, "Cruel Celebrant", Zone::Battlefield);
    let partner = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let protected = put(&mut g, Q, "Forest", Zone::Battlefield);
    g.grant_keyword_effects(
        &[protected],
        g.object_ref(protected),
        Keywords::CANT_BE_SACRIFICED,
    );
    cast(&mut g, spell, Some(Target::Card(stolen)));
    let mut illegal = g.clone();
    illegal.move_object(stolen, Zone::Hand);
    settle(&mut illegal);
    assert!(illegal.on_battlefield(creature) && illegal.on_battlefield(dying));
    passes(&mut g);
    let view = g.object_view(stolen);
    assert_eq!(view.controller, P);
    assert!(!view.tapped && view.keywords.contains(Keywords::HASTE));
    let public = g.observe(Q).effect_choice.unwrap();
    assert_eq!(
        public.kind,
        EffectChoiceKind::SacrificeDistinctCardTypes(TYPES)
    );
    assert_eq!(public.required, [5, 2]);
    assert!(!public.optional);
    assert_eq!(g.actor(), Some(P));
    cannot_pick(&mut g, dying);
    let mut stale = g.object_ref(stolen);
    stale.generation += 1;
    reject(&mut g, Action::Sacrifice { object: stale });
    pick(&mut g, stolen);
    cannot_pick(&mut g, stolen);
    pick(&mut g, artifact);
    // Creature forces the earlier two choices into artifact and land.
    pick(&mut g, creature);
    cannot_pick(&mut g, land);
    assert_eq!(
        g.observe(Q).effect_choice.unwrap().candidates,
        [g.object_ref(enchantment), g.object_ref(walker)]
    );
    pick(&mut g, walker);
    pick(&mut g, enchantment);
    assert_eq!(g.actor(), Some(Q));
    cannot_pick(&mut g, protected);
    cannot_pick(&mut g, stolen);
    let ours = [stolen, artifact, creature, walker, enchantment];
    for viewer in [P, Q] {
        let choice = g.observe(viewer).effect_choice.unwrap();
        assert_eq!(choice.selected[P.index()], ours.map(|id| g.object_ref(id)));
        assert_eq!(
            choice.candidates,
            [g.object_ref(dying), g.object_ref(partner)]
        );
    }
    pick(&mut g, partner);
    reject(&mut g, Action::FinishEffectChoice);
    assert!(
        ours.iter()
            .chain([&dying, &partner])
            .all(|&id| g.on_battlefield(id))
    );
    assert!(g.state.pending_triggers.is_empty());
    pick(&mut g, dying);
    for id in ours.into_iter().chain([dying, partner]) {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.object_view(stolen).owner, Q);
    assert!(g.on_battlefield(land) && g.on_battlefield(protected));
    assert_eq!(
        g.state.players[P.index()].permanents_sacrificed_this_turn,
        5
    );
    assert_eq!(
        g.state.players[Q.index()].permanents_sacrificed_this_turn,
        2
    );
    flows::advance(&mut g, |g| g.state.pending == Pending::Priority);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 22);
    assert_eq!(g.state.players[P.index()].life, 18);
}

#[test]
fn distinct_sacrifices_fill_only_the_slots_with_distinct_legal_witnesses() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &RELEASE)]);
    let mut g = scenario(P);
    let spell = spawn(&mut g, P, Card::Divination, Zone::Hand);
    let land = put(&mut g, Q, "Darksteel Citadel", Zone::Battlefield);
    let [a, b, c] = [(); 3].map(|_| put(&mut g, Q, "Bear Cub", Zone::Battlefield));
    cast(&mut g, spell, None);
    passes(&mut g);
    // Three types are present but the artifact land can fill only one slot.
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.observe(P).effect_choice.unwrap().required, [0, 2]);
    pick(&mut g, b);
    cannot_pick(&mut g, a);
    cannot_pick(&mut g, c);
    pick(&mut g, land);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert_eq!(g.object_view(b).zone, Zone::Graveyard);
    assert!(g.on_battlefield(a) && g.on_battlefield(c));
}
