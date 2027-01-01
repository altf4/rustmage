//! Priority actions from a resolved group of temporary activation grants.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[Instruction::GrantTargetActivationUntilEndOfTurn(0)],
    ),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::FightSource],
    )],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn grant(g: &mut Game, template: Card, id: CardId, timestamp: u64) {
    g.grant_recipient_ability(
        g.object_ref(id),
        template,
        SelfGrantedAbilityKind::Activated { ability: 0 },
        timestamp,
        Some(g.state.turn),
    );
}

#[test]
fn priority_menu_visits_only_matching_grants_per_recipient() {
    let template = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(template, &FIGHT)]);
    let p = Player::P0;
    for (bodies, grants) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        for foreign in [false, true] {
            let mut g = scenario(p);
            let opponent = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
            let creatures = (0..bodies)
                .map(|_| put(&mut g, p, "Grizzly Bears", Zone::Battlefield))
                .collect::<Vec<_>>();
            // Keep the payable output fixed. In one world most recipients
            // are tapped. In the other, unrelated untapped creatures must
            // also check for mana grants before looking for activations.
            if !foreign {
                for &card in &creatures[1..] {
                    g.state.objects[card as usize].tapped = true;
                }
            }
            let first = g.next_role_timestamp();
            grant(&mut g, template, creatures[0], first);
            for i in 0..grants - 1 {
                let id = if foreign {
                    opponent
                } else {
                    creatures[1 + i % (bodies - 1)]
                };
                let time = g.next_role_timestamp();
                grant(&mut g, template, id, time);
            }
            Game::limit_next_legality_check(96 * (g.state.objects.len() + grants));
            let menu = g.legal_action_space();
            assert!(
                !menu.manual_actions,
                "priority rescanned {grants} grants for {bodies} bodies (foreign={foreign})"
            );
            let actual = menu
                .choices
                .iter()
                .filter_map(|a| match a {
                    Action::AnnounceSelfGrantedAbility {
                        source,
                        grant_timestamp,
                        ..
                    } => Some((*source, *grant_timestamp)),
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(actual, [(g.object_ref(creatures[0]), first)]);
        }
    }
}

#[test]
fn activation_grants_preserve_order_layers_and_live_mana_providers() {
    let template = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(template, &FIGHT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let provider = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let shared = g.next_role_timestamp();
    grant(&mut g, template, b, shared);
    grant(&mut g, template, a, shared);
    let time = g.next_role_timestamp();
    g.grant_recipient_ability(
        g.object_ref(provider),
        template,
        SelfGrantedAbilityKind::ControlledPermanentTapMana {
            kinds: CREATURE_KIND,
            colors: colors::GREEN,
        },
        time,
        None,
    );
    let late = g.next_role_timestamp();
    grant(&mut g, template, b, late);
    let make = |card, grant_timestamp| Action::AnnounceSelfGrantedAbility {
        source: g.object_ref(card),
        grant_timestamp,
        counter_payment: Counters::default(),
    };
    let first = make(a, shared);
    let second = make(b, shared);
    let last = make(b, late);
    let fights = |g: &Game| {
        g.legal_actions()
            .into_iter()
            .filter(|a| matches!(a, Action::AnnounceSelfGrantedAbility { .. }))
            .collect::<Vec<_>>()
    };
    assert_eq!(fights(&g), [first.clone(), second.clone(), last.clone()]);
    // No surrounding menu or cache is required for direct checks.
    let mut seen = Vec::new();
    assert!(g.visit_self_granted_activations(b, p, true, &mut |action| {
        seen.push(action);
        true
    }));
    assert_eq!(seen, std::slice::from_ref(&second));
    let tap = Action::TapGrantedMana {
        card: b,
        grantor: g.object_ref(provider),
        production: [0, 0, 0, 0, 1, 0],
    };
    assert!(g.legal_actions().contains(&tap));
    let saved = g.snapshot();
    let index = g.legal_actions().iter().position(|a| *a == last).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, g.revision(), index).unwrap();
    act(&mut g, last.clone());
    assert_eq!(indexed.snapshot(), g.snapshot());
    g.restore(&saved).unwrap();
    g.change_controller(g.object_ref(provider), p.other());
    reject(&mut g, tap);
    assert_eq!(fights(&g), [first.clone(), second, last]);
    let aura = put(&mut g, p, "Witness Protection", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(b));
    let latest = g.next_role_timestamp();
    grant(&mut g, template, b, latest);
    let surviving = Action::AnnounceSelfGrantedAbility {
        source: g.object_ref(b),
        grant_timestamp: latest,
        counter_payment: Counters::default(),
    };
    assert_eq!(fights(&g), [first.clone(), surviving.clone()]);
    g.move_object(a, Zone::Exile);
    g.move_object(a, Zone::Battlefield);
    reject(&mut g, first);
    assert_eq!(fights(&g), [surviving]);
}
