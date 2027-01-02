//! Layer-four land subtypes, exact attachment links and intrinsic mana.
use crate::{
    forks::{aim, branch},
    support::*,
};
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ALL_TYPES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedLandAllBasicTypes],
    }],
    ..CardRules::EMPTY
};

fn attach(g: &mut Game, player: Player, land: CardId) -> CardId {
    let aura = put(g, player, "Pacifism", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(land));
    aura
}

fn red(g: &Game, land: CardId) -> Action {
    Action::TapGrantedMana {
        card: land,
        grantor: g.object_ref(land),
        production: [0, 0, 0, 1, 0, 0],
    }
}

fn has_all(g: &Game, land: CardId) -> bool {
    let view = g.object_view(land);
    BasicLandType::ALL
        .into_iter()
        .all(|kind| view.has_subtype(kind.name()))
}

#[test]
fn land_timeline_only_reads_attachments_on_that_incarnation() {
    let p = Player::P0;
    for (sources, count) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        let mut g = scenario(p);
        let lands: Vec<_> = (0..count)
            .map(|_| put(&mut g, p, "Forest", Zone::Battlefield))
            .collect();
        for _ in 0..sources {
            let aura = put(&mut g, p.other(), "Lithoform Blight", Zone::Battlefield);
            g.state.objects[aura as usize].attached_to = Some(g.object_ref(lands[0]));
        }
        Game::limit_next_legality_check(32 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                for &land in &lands {
                    let timeline = subtypes::basic_land_timeline(&g, land);
                    assert_eq!(timeline.lost_original_types, land == lands[0]);
                }
            })
        })
        .expect("land timelines revisited unrelated attachments");
    }
}

#[test]
fn attached_types_preserve_other_subtypes_abilities_and_only_affect_that_land() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &ALL_TYPES)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let cave = put(&mut g, p, "Hidden Courtyard", Zone::Battlefield);
    let other = put(&mut g, p, "Plains", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let aura = put(&mut g, p, "Pacifism", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(cave)));
    settle(&mut g);
    let second = attach(&mut g, p.other(), cave);
    assert!(has_all(&g, cave) && g.has_subtype(cave, "Cave"));
    assert!(!g.object_view(cave).card.is_basic_land());
    assert!(!has_all(&g, other) && !has_all(&g, foreign));
    assert_eq!(
        g.stat_value(StatValue::ControllerDomain, g.object_ref(cave), p),
        5
    );
    assert_eq!(
        g.stat_value(
            StatValue::ControllerDomain,
            g.object_ref(foreign),
            p.other()
        ),
        1
    );
    let menu = g.legal_actions();
    assert!(menu.contains(&Action::AnnounceActivate {
        card: cave,
        ability: 1,
        counter_payment: Counters::default()
    }));
    assert!(menu.contains(&Action::TapMana { card: cave }));
    assert_eq!(
        menu.iter()
            .filter(|a| matches!(a, Action::TapGrantedMana { card, .. } if *card == cave))
            .count(),
        4
    );
    let tap = red(&g, cave);
    assert!(menu.contains(&tap));
    g.move_object(aura, Zone::Graveyard);
    assert!(has_all(&g, cave));
    let mut detached = g.clone();
    detached.state.objects[second as usize].attached_to = None;
    reject(&mut detached, tap.clone());
    assert!(!detached.has_subtype(cave, "Mountain"));
    let old = g.object_ref(cave);
    g.move_object(cave, Zone::Exile);
    g.move_object(cave, Zone::Battlefield);
    assert_ne!(g.object_ref(cave), old);
    assert!(!has_all(&g, cave));
    reject(&mut g, tap);
}

#[test]
fn foreign_aura_funds_manual_and_automatic_mana_for_the_land_controller() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &ALL_TYPES)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let land = put(&mut g, p, "Forest", Zone::Battlefield);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        let announce = Action::AnnounceCast { card: spell };
        g.state.players[p.index()].mana = [0; 6];
        reject(&mut g, announce.clone());
        let aura = attach(&mut g, p.other(), land);
        let mut wrong_actor = g.clone();
        wrong_actor.state.priority = p.other();
        let tap = red(&g, land);
        reject(&mut wrong_actor, tap.clone());
        let mut removed = g.clone();
        removed.move_object(aura, Zone::Graveyard);
        reject(&mut removed, announce.clone());
        branch(&mut g, announce);
        aim(&mut g, Target::Player(p.other()));
        let mut automatic = g.clone();
        let id = automatic.observe(p).attempt.unwrap().attempt_id;
        let result = automatic
            .auto_pay_mana(p, automatic.revision(), id, &Default::default())
            .unwrap();
        assert!(
            matches!(
                result.status,
                AutoTapStatus::Paid | AutoTapStatus::Completed
            ),
            "{result:?}"
        );
        if matches!(automatic.state.pending, Pending::PayCosts { .. }) {
            pay(&mut automatic);
        }
        branch(&mut g, tap);
        assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 1, 0, 0]);
        pay(&mut g);
        for paid in [&mut g, &mut automatic] {
            settle(paid);
            assert_eq!(paid.state.players[p.other().index()].life, 18);
            assert_eq!(paid.state.players[p.index()].mana, [0; 6]);
            assert!(paid.object_view(land).tapped);
        }
    }
}

#[test]
fn land_grants_start_before_ability_loss_and_follow_later_type_setters() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &ALL_TYPES)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let aura = attach(&mut g, p, land);
    let tap = red(&g, land);
    g.remove_abilities_exact(
        &[g.object_ref(aura)],
        g.object_ref(land),
        p,
        AnimationDuration::EndOfTurn,
    );
    assert!(!g.printed_abilities_available(aura));
    assert!(has_all(&g, land));
    assert!(g.legal_actions().contains(&tap));
    let mut blanked = g.clone();
    blanked.remove_abilities_exact(
        &[blanked.object_ref(land)],
        blanked.object_ref(aura),
        p,
        AnimationDuration::EndOfTurn,
    );
    assert!(has_all(&blanked, land));
    reject(&mut blanked, tap.clone());
    let blight = put(&mut g, p, "Lithoform Blight", Zone::Battlefield);
    g.state.objects[blight as usize].attached_to = Some(g.object_ref(land));
    assert!(!has_all(&g, land));
    reject(&mut g, tap.clone());
    let newer = attach(&mut g, p, land);
    assert!(has_all(&g, land));
    assert!(g.legal_actions().contains(&tap));
    g.move_object(newer, Zone::Graveyard);
    assert!(!has_all(&g, land));
    g.move_object(blight, Zone::Graveyard);
    assert!(has_all(&g, land));
}

#[test]
fn repeated_additions_share_land_provider_timestamps() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &ALL_TYPES)]);
    for (sources, count) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        let p = Player::P1;
        let mut g = scenario(p);
        let lands: Vec<_> = (0..count)
            .map(|_| put(&mut g, p, "Plains", Zone::Battlefield))
            .collect();
        for i in 0..sources {
            attach(&mut g, p.other(), lands[i % count]);
        }
        Game::take_characteristic_provider_rows();
        Game::limit_next_legality_check(200 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                let layers = ability_evaluation::evaluate_abilities(&g);
                for (i, &land) in lands.iter().enumerate() {
                    assert_eq!(g.has_subtype(land, "Forest"), i < sources);
                    assert_eq!(
                        layers.result.objects[land as usize].mana.len(),
                        if i < sources { 5 } else { 1 }
                    );
                }
            });
        })
        .expect("each exact attachment must share a single provider visit");
        assert_eq!(Game::take_characteristic_provider_rows(), sources);
    }
}
