//! Other-player untap actions and the corresponding creature timing permission.
use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const GRANTS: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::UntapControlledCreaturesAndLandsDuringOtherUntapSteps,
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CastTiming(CastFilter::Creature)],
        },
    ],
    ..CardRules::EMPTY
};

const NEVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(UntapRestriction::All)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn other_creatures_and_lands_untap_once_with_active_side_or_skip_together() {
    let _fixture =
        fixture_rules::activate(&[(Card::GrizzlyBears, &GRANTS), (Card::HillGiant, &NEVER)]);
    for p in [P, Q] {
        let q = p.other();
        let mut g = scenario(p);
        let [a, b] = [(); 2].map(|_| put(&mut g, p, "Grizzly Bears", Zone::Battlefield));
        let land = put(&mut g, p, "Forest", Zone::Battlefield);
        let both = put(&mut g, p, "Forest", Zone::Battlefield);
        g.change_object_form(
            g.object_ref(both),
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                base: Some((3, 3)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            },
            AnimationTypeMode::AddCreature,
        );
        assert_eq!(
            g.object_view(both).kinds & (CREATURE_KIND | LAND_KIND),
            CREATURE_KIND | LAND_KIND
        );
        let borrowed = put(&mut g, q, "Bear Cub", Zone::Battlefield);
        g.change_controller(g.object_ref(borrowed), p);
        let never = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut g, p, "Darksteel Ingot", Zone::Battlefield);
        let active = put(&mut g, q, "Forest", Zone::Battlefield);
        let locked = put(&mut g, q, "Bear Cub", Zone::Battlefield);
        g.prevent_next_controller_untaps(vec![land, locked]);
        for id in [a, b, land, both, borrowed, never, artifact, active, locked] {
            g.state.objects[id as usize].tapped = true;
        }
        g.add_counter(both, CounterKind::Stun, 2);
        g.add_counter(never, CounterKind::Stun, 1);
        let mut blanked = g.clone();
        let refs = [a, b].map(|id| g.object_ref(id));
        blanked.remove_abilities_exact(&refs, refs[0], p, AnimationDuration::Permanent);
        let mut skipped = g.clone();
        skipped.skip_next_untap_step(q);
        for (mut game, enabled, step) in [
            (g, true, true),
            (blanked, false, true),
            (skipped, false, false),
        ] {
            game.state.step = Step::End;
            act(&mut game, Action::Pass);
            branch(&mut game, Action::Pass);
            assert_eq!(game.state.step, Step::Upkeep);
            assert_eq!(game.state.active, q);
            for id in [a, b, land, borrowed] {
                assert_eq!(game.object_view(id).tapped, !enabled);
            }
            assert_eq!(game.object_view(active).tapped, !step);
            for id in [never, artifact, both, locked] {
                assert!(game.object_view(id).tapped);
            }
            assert_eq!(game.counter_count(never, CounterKind::Stun), 1);
            assert_eq!(
                game.counter_count(both, CounterKind::Stun),
                if enabled { 1 } else { 2 }
            );
            // Only the currently active controller's restriction could expire.
            game.state.objects[land as usize].tapped = true;
            game.state.step = Step::End;
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert!(game.object_view(land).tapped);
        }
    }
}

#[test]
fn offturn_creature_timing_applies_to_permitted_origins_but_excludes_a_bestowed_aura() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANTS)]);
    let mut g = scenario(P);
    g.state.active = Q;
    g.state.step = Step::Upkeep;
    let ordinary = put(&mut g, P, "Nyxborn Rollicker", Zone::Hand);
    let exiled = put(&mut g, P, "Bear Cub", Zone::Exile);
    g.grant_exile_play_permission_with_expiry(
        P,
        g.object_ref(exiled),
        None,
        ExilePlayExpiry::WhileExiled,
    )
    .unwrap();
    let spells = [
        Action::AnnounceCast { card: ordinary },
        Action::AnnounceExile { card: exiled },
    ];
    for action in spells.clone() {
        reject(&mut g, action);
    }
    let enabler = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    for (action, id) in spells.into_iter().zip([ordinary, exiled]) {
        let mut c = g.clone();
        branch(&mut c, action.clone());
        pay(&mut c);
        settle(&mut c);
        assert!(c.on_battlefield(id));
        assert!(!c.keywords(id).contains(Keywords::FLASH));
        let mut stolen = g.clone();
        stolen.change_controller(stolen.object_ref(enabler), Q);
        reject(&mut stolen, action);
    }
    let aura = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(ordinary),
        face: CastFace::Bestow,
        cost: ManaCost::with_symbols(1, &[ChoiceColor::Red]),
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    reject(&mut g, aura.clone());
    g.state.active = P;
    g.state.step = Step::Main1;
    branch(&mut g, aura);
}

#[test]
fn other_untap_recipient_union_uses_one_provider_and_object_pass() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANTS)]);
    for n in [40, 171] {
        let mut g = scenario(Q);
        let mut expected = Vec::new();
        for _ in 0..n {
            for name in ["Grizzly Bears", "Forest", "Darksteel Ingot"] {
                let id = put(&mut g, P, name, Zone::Battlefield);
                g.state.objects[id as usize].tapped = true;
                if name != "Darksteel Ingot" {
                    expected.push(id);
                }
            }
        }
        Game::limit_next_legality_check(140 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                assert_eq!(g.other_untap_step_objects(), expected)
            })
        })
        .expect("duplicate providers share one recipient scan");
    }
}
