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
