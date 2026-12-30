//! Shared creature-type bonuses belong to the Equipment controller's army.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const GEAR: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentBonusForSharedCreatureTypes],
    }],
    ..CardRules::EMPTY
};

#[test]
fn shared_types_count_each_creature_once_and_use_the_equipment_controller() {
    let card = Card::from_name("Bone Saw").unwrap();
    let _scope = fixture_rules::activate(&[(card, &GEAR)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let gear = spawn(&mut g, p, card, Zone::Battlefield);
    let wearer = put(&mut g, p, "Worthy Knight", Zone::Battlefield);
    let companion = put(&mut g, p, "Dauntless Bodyguard", Zone::Battlefield);
    let shapeshifter = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p.other(), "Worthy Knight", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(wearer)));
    assert_eq!(stats(&g, wearer), (4, 4));
    g.change_controller(g.object_ref(wearer), p.other());
    assert_eq!(stats(&g, wearer), (4, 4));
    g.move_object(companion, Zone::Graveyard);
    assert_eq!(stats(&g, wearer), (3, 3));
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(shapeshifter)));
    assert_eq!(stats(&g, wearer), (2, 2));
    assert_eq!(stats(&g, shapeshifter), (2, 2));
    g.move_object(bear, Zone::Exile);
    assert_eq!(stats(&g, shapeshifter), (1, 1));
    g.change_controller(g.object_ref(gear), p.other());
    assert_eq!(stats(&g, shapeshifter), (3, 3));
}

#[test]
fn repeated_bearers_reuse_one_attachment_and_type_inventory() {
    let card = Card::from_name("Bone Saw").unwrap();
    let _scope = fixture_rules::activate(&[(card, &GEAR)]);
    let p = Player::P0;
    for (size, providers) in [(40, 1), (40, 40), (171, 1), (171, 171)] {
        let mut g = scenario(p);
        let bearers = (0..size)
            .map(|_| put(&mut g, p, "Bear Cub", Zone::Battlefield))
            .collect::<Vec<_>>();
        for &host in bearers.iter().take(providers) {
            let gear = spawn(&mut g, p, card, Zone::Battlefield);
            g.state.objects[gear as usize].attached_to = Some(g.object_ref(host));
        }
        put(&mut g, p, "Kemba, Kha Enduring", Zone::Battlefield);
        for attacking in [false, true] {
            if attacking {
                g.state
                    .attackers
                    .extend(bearers.iter().map(|&card| Attacker {
                        card,
                        defender: Some(CombatDefender::Player(p.other())),
                        blocked: false,
                    }));
                g.state.step = Step::Blockers;
            }
            let budget = 240 * g.state.objects.len();
            Game::limit_next_legality_check(budget);
            g.check_work(|| ability_evaluation::evaluate_abilities(&g))
                .expect("indexed attachment abilities");
            Game::limit_next_legality_check(budget);
            g.check_work(|| {
                let query = g.characteristic_query();
                for (pos, &id) in bearers.iter().enumerate() {
                    let bonus = if pos < providers { size as i128 } else { 0 };
                    let stats = query.stats(id);
                    assert_eq!((stats.power, stats.toughness), (2 + bonus, 2 + bonus));
                }
            })
            .unwrap_or_else(|| {
                panic!("too much work for {size} bearers and {providers} attachments")
            });
        }
    }
}

#[test]
fn late_bearers_do_not_multiply_static_work_for_the_unattached_prefix() {
    let card = Card::from_name("Bone Saw").unwrap();
    let _scope = fixture_rules::activate(&[(card, &GEAR)]);
    let p = Player::P0;
    for n in [40, 171] {
        let mut g = scenario(p);
        let army = (0..2 * n)
            .map(|_| put(&mut g, p, "Bear Cub", Zone::Battlefield))
            .collect::<Vec<_>>();
        for &id in &army[n..] {
            put(&mut g, p, "Rat Colony", Zone::Battlefield);
            let gear = spawn(&mut g, p, card, Zone::Battlefield);
            g.state.objects[gear as usize].attached_to = Some(g.object_ref(id));
        }
        Game::take_layered_stat_work();
        let query = g.characteristic_query();
        for (i, &id) in army.iter().enumerate() {
            assert_eq!(
                query.stats(id).power,
                if i < n { 2 } else { 2 * n as i128 + 1 }
            );
        }
        let (visits, _) = Game::take_layered_stat_work();
        assert!(
            visits <= 4 * n,
            "{visits} provider visits with {n} late bearers"
        );
    }
}
