//! Named materials use the proposed payment world's printed or copied name.
use crate::{forks::branch, passes, support::*};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const fn named_cost(action: CostAction) -> ActivatedAbility {
    const PROGRAM: &[Instruction] = &[Instruction::gain_life(1)];
    ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action,
                    any: &[CostMatch::Name("Grizzly Bears")],
                },
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::BLACK)
        },
        PROGRAM,
    )
}

const GROUP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        named_cost(CostAction::SacrificePermanents(6)),
        named_cost(CostAction::Sacrifice),
    ],
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn material(object: ObjectRef) -> Action {
    Action::ChooseAdditionalCost { object }
}

#[test]
fn six_named_creatures_can_include_the_source_a_clone_and_a_token() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUP)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let [source, a, b, c] =
            [(); 4].map(|_| spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield));
        let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let enemy = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
        let copy = put(&mut g, p, "Mirror Image", Zone::Hand);
        cast(&mut g, copy, None);
        passes(&mut g);
        let object = Some(g.object_ref(source));
        branch(&mut g, Action::ChooseEntryCopy { object });
        settle(&mut g);
        assert_eq!(g.object_view(copy).name(), "Grizzly Bears");
        let all = activate(source, 0);
        reject(&mut g, all.clone());
        let duplicate = put(&mut g, p, "Quasiduplicate", Zone::Hand);
        cast(&mut g, duplicate, Some(Target::Card(source)));
        settle(&mut g);
        let token = g
            .state
            .objects
            .iter()
            .enumerate()
            .find_map(|(id, o)| {
                (o.is_token() && o.zone == Zone::Battlefield).then_some(id as CardId)
            })
            .unwrap();
        assert_eq!(g.object_view(token).name(), "Grizzly Bears");
        g.state.players[p.index()].mana = [0; 6];
        reject(&mut g, all.clone());
        let land = put(&mut g, p, "Swamp", Zone::Battlefield);
        branch(&mut g, all);
        let denied = [other, enemy, land].map(|id| material(g.object_ref(id)));
        let order = [copy, source, token, b, a, c];
        for (i, id) in order.into_iter().enumerate() {
            assert_eq!(g.state.pending, Pending::AdditionalCost { player: p });
            assert!(g.observe(p.other()).additional_cost.is_none());
            let menu = g.legal_actions();
            assert_eq!(
                menu.iter()
                    .filter(|row| matches!(row, Action::ChooseAdditionalCost { .. }))
                    .count(),
                6 - i
            );
            if i == 0 {
                for bad in &denied {
                    reject(&mut g, bad.clone());
                }
            } else {
                let twice = material(g.object_ref(order[i - 1]));
                reject(&mut g, twice);
            }
            for chosen in order {
                assert_eq!(g.object_view(chosen).zone, Zone::Battlefield);
            }
            let choice = material(g.object_ref(id));
            branch(&mut g, choice);
        }
        branch(&mut g, Action::TapMana { card: land });
        pay(&mut g);
        assert!(g.object_view(land).tapped);
        for id in [source, a, b, c, copy] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        for id in [other, enemy] {
            assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        }
        assert_eq!(g.state.players[p.index()].life, 20);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 21);
    }
}

#[test]
fn single_named_cost_rejects_a_creature_of_the_same_subtype_and_a_stale_payment() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUP)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let stale = material(g.object_ref(source));
    g.move_object(source, Zone::Exile);
    g.move_object(source, Zone::Battlefield);
    branch(&mut g, activate(source, 1));
    reject(&mut g, stale);
    let wrong = material(g.object_ref(other));
    reject(&mut g, wrong);
    let valid = material(g.object_ref(source));
    branch(&mut g, valid);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.object_view(other).zone, Zone::Battlefield);
    assert_eq!(g.state.players[p.index()].life, 21);
}

#[test]
fn only_the_live_name_matters_for_a_material_that_lost_its_abilities() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUP)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let [source, member, ..] =
        [(); 6].map(|_| spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield));
    let group = activate(source, 0);
    assert!(g.legal_actions().contains(&group));
    for (name, eligible) in [("Witness Protection", false), ("Mystic Subdual", true)] {
        let aura = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(member)));
        settle(&mut g);
        let menu = g.legal_actions();
        assert_eq!(menu.contains(&group), eligible);
        assert!(!menu.contains(&activate(member, 0)));
        if !eligible {
            reject(&mut g, group.clone());
        }
        g.move_object(aura, Zone::Graveyard);
        assert!(g.legal_actions().contains(&group));
    }
}

#[test]
fn independent_sacrifice_materials_share_one_payment_projection() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GROUP)]);
    let p = Player::P0;
    for width in [6, 40, 171] {
        let mut g = scenario(p);
        let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        for _ in 0..width {
            put(&mut g, p, "Bear Cub", Zone::Battlefield);
        }
        let mut eligible: Vec<_> = (0..width)
            .map(|_| {
                let id = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
                material(g.object_ref(id))
            })
            .collect();
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
        act(&mut g, activate(source, 0));
        let budget = 4096 + 256 * g.state.objects.len();
        for _ in 0..6 {
            Game::take_choice_checks();
            Game::take_sacrifice_prohibition_provider_rows();
            Game::limit_next_legality_check(budget);
            let menu = g.legal_action_space();
            assert!(!menu.manual_actions, "width {width}");
            // A single six-member witness and one shared current-state pass.
            let providers = Game::take_sacrifice_prohibition_provider_rows();
            assert!(
                providers <= 7 * g.state.objects.len(),
                "{providers} at {width}"
            );
            assert_eq!(
                Game::take_choice_checks(),
                0,
                "per-candidate funding at {width}"
            );
            let offered: Vec<_> = menu
                .choices
                .iter()
                .filter(|a| matches!(a, Action::ChooseAdditionalCost { .. }))
                .cloned()
                .collect();
            assert_eq!(offered, eligible);
            let last = eligible.pop().unwrap();
            let index = menu.choices.iter().position(|a| *a == last).unwrap();
            let mut indexed = g.clone();
            Game::limit_next_legality_check(budget);
            indexed.apply_index(p, g.revision(), index).unwrap();
            Game::limit_next_legality_check(budget);
            act(&mut g, last);
            assert_eq!(g.snapshot(), indexed.snapshot());
        }
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 21);
    }
}
