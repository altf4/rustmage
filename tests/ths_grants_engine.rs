//! Static nonmana grants to a controlled creature subtype.
use crate::{
    forks::{aim, branch},
    support::*,
};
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

#[test]
fn surviving_subtype_grants_track_controller_loss_and_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Youthful Knight", Zone::Battlefield);
    let hand = put(&mut g, p, "Youthful Knight", Zone::Hand);
    let old = grant(&g, ally, first);
    assert!(g.legal_actions().contains(&old));
    for invalid in [enemy, hand, first] {
        let action = grant(&g, invalid, first);
        reject(&mut g, action);
    }
    g.remove_abilities_exact(
        &[g.object_ref(ally)],
        g.object_ref(enemy),
        p.other(),
        AnimationDuration::EndOfTurn,
    );
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let latest = grant(&g, ally, second);
    reject(&mut g, old);
    let visible = g.object_view(ally).abilities.unwrap().grants;
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].grantor, g.object_ref(second));
    assert!(g.legal_actions().contains(&latest));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(second), p.other());
    reject(&mut stolen, latest.clone());
    assert!(stolen.object_view(enemy).grant_available(
        stolen.object_ref(second),
        Card::HillGiant,
        0,
        None
    ));
    let mut blanked = g.clone();
    blanked.remove_abilities_exact(
        &[blanked.object_ref(second)],
        blanked.object_ref(enemy),
        p.other(),
        AnimationDuration::EndOfTurn,
    );
    reject(&mut blanked, latest.clone());
    g.move_object(second, Zone::Hand);
    g.move_object(second, Zone::Battlefield);
    reject(&mut g, latest);
    assert!(g.legal_actions().contains(&grant(&g, ally, second)));
}

#[test]
fn subtype_grant_uses_the_tapped_creature_as_the_damage_source() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
    let packet = g.activation_packet(p, first, 0);
    g.add_creature_types(&packet, Subject::Source, &["Human"]);
    assert!(g.legal_actions().contains(&grant(&g, first, first)));
    let action = grant(&g, ally, second);
    let mut sick = g.clone();
    sick.state.objects[ally as usize].summoning_sick = true;
    reject(&mut sick, action.clone());
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    let life = g.state.players[p.other().index()].life;
    let saved = g.snapshot();
    branch(&mut g, action);
    aim(&mut g, Target::Player(p.other()));
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.object_view(ally).tapped);
    assert!(!g.object_view(second).tapped);
    assert_eq!(
        g.state.stack.last().unwrap().source.unwrap().object,
        g.object_ref(ally)
    );
    g.move_object(second, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, life - 1);
    g.restore(&saved).unwrap();
    assert_eq!(g.snapshot(), saved);
}
