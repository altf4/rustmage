//! Static nonmana grants to a controlled creature subtype.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const HUMAN_PING: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SubtypeActivation {
            subtype: "Human",
            creatures_only: true,
            controlled_only: true,
            condition: StatValue::Fixed(1),
            ability: 0,
        }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        one(TargetRule::Any),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};

fn grant(game: &Game, card: CardId, provider: CardId) -> Action {
    Action::AnnounceSubtypeGrant {
        source: game.object_ref(card),
        grantor: game.object_ref(provider),
        ability: 0,
    }
}

#[test]
fn static_subtype_grants_only_expand_payable_actions() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P0;
    for (sources, recipients) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        for (name, tapped, payable) in [
            ("Bear Cub", false, true),
            ("Youthful Knight", true, true),
            ("Youthful Knight", false, false),
            ("Youthful Knight", false, true),
        ] {
            let mut g = scenario(p);
            let providers: Vec<_> = (0..sources)
                .map(|_| put(&mut g, p, "Hill Giant", Zone::Battlefield))
                .collect();
            let army: Vec<_> = (0..recipients)
                .map(|_| put(&mut g, p, name, Zone::Battlefield))
                .collect();
            for &card in &army {
                g.state.objects[card as usize].tapped = tapped;
            }
            if !payable {
                g.state.players[p.index()].mana = [0; 6];
            }
            let n = g.state.objects.len();
            let available = name == "Youthful Knight" && !tapped && payable;
            let emitted = if available { sources * recipients } else { 0 };
            Game::limit_next_legality_check(180 * n);
            let layers = g
                .check_work(|| ability_evaluation::evaluate_abilities(&g))
                .unwrap_or_else(|| {
                    panic!("layer six rescanned {sources} providers for {recipients} {name}")
                });
            assert_eq!(
                layers.result.objects[providers[0] as usize].keywords,
                Keywords::NONE
            );
            Game::limit_next_legality_check(300 * n + 10 * emitted);
            let menu = g.legal_action_space();
            assert!(
                !menu.manual_actions,
                "priority rescanned {sources} providers for {recipients} {name} (tapped={tapped}, payable={payable})"
            );
            let mut actual = menu
                .choices
                .iter()
                .filter(|a| matches!(a, Action::AnnounceSubtypeGrant { .. }));
            if available {
                for &card in &army {
                    for &provider in &providers {
                        assert_eq!(actual.next(), Some(&grant(&g, card, provider)));
                    }
                }
            }
            assert_eq!(actual.next(), None);
            for (provider, legal) in [(providers[sources - 1], available), (army[0], false)] {
                let request = grant(&g, army[recipients - 1], provider);
                Game::limit_next_legality_check(300 * n);
                assert_eq!(
                    g.check_work(|| g.visit_requested_actions(Some(&request), |a| a == request)),
                    Some(legal)
                );
            }
        }
    }
}
