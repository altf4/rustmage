//! Choice-bound continuous effects in live and projected worlds.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::{
    ability_world::CharacteristicWorld,
    funding::{FundingGoal, FundingState},
};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ChosenColorCreaturesYouControl,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 1,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::LiveBonus(0, BONUS)],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn chosen_color_tracks_the_exact_source_its_controller_and_its_own_color() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _scope = fixture_rules::activate(&[(bear, &PROVIDER)]);
    let mut g = scenario(P);
    let source = spawn(&mut g, P, bear, Zone::Battlefield);
    let own = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let multicolor = put(&mut g, P, "Centaur Healer", Zone::Battlefield);
    assert_eq!(stats(&g, source), (2, 2));
    let original = g.object_ref(source);
    g.set_entry_value(original, EntryChoiceValue::Color(ChoiceColor::Green));
    assert_eq!(stats(&g, source), (3, 3));
    assert_eq!(stats(&g, multicolor), (4, 4));
    assert_eq!(stats(&g, own), (3, 3));
    assert_eq!(stats(&g, theirs), (2, 2));
    let goal = FundingGoal {
        actor: P,
        source: None,
        reserve: None,
        required: [0; 6],
        generic: 0,
    };
    assert_eq!(FundingState::from_game(&g, &goal).power(own), 3);
    g.change_controller(original, Q);
    assert_eq!(stats(&g, theirs), (3, 3));
    assert_eq!(stats(&g, own), (2, 2));
    assert_eq!(stats(&g, source), (3, 3));
    g.move_object(source, Zone::Graveyard);
    g.move_object(source, Zone::Battlefield);
    assert_ne!(original, g.object_ref(source));
    assert_eq!(stats(&g, own), (2, 2));
    assert_eq!(stats(&g, theirs), (2, 2));
}

#[test]
fn chosen_color_providers_and_recipients_scale_independently() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _scope = fixture_rules::activate(&[(bear, &PROVIDER)]);
    for (providers, recipients) in [(1, 40), (1, 171), (40, 1), (171, 1), (40, 40), (171, 171)] {
        let mut g = scenario(P);
        for _ in 0..providers {
            let source = spawn(&mut g, P, bear, Zone::Battlefield);
            g.set_entry_value(
                g.object_ref(source),
                EntryChoiceValue::Color(ChoiceColor::Green),
            );
        }
        let green: Vec<_> = (0..recipients)
            .map(|_| put(&mut g, P, "Grizzly Bears", Zone::Battlefield))
            .collect();
        let blue = put(&mut g, P, "Air Elemental", Zone::Battlefield);
        for attack in [false, true] {
            if attack {
                for &card in &green {
                    g.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    });
                }
            }
            let limit = 200 * g.state.objects.len();
            Game::limit_next_legality_check(limit);
            g.check_work(|| ability_evaluation::evaluate_abilities(&g))
                .expect("one ability evaluation");
            Game::limit_next_legality_check(limit);
            g.check_work(|| {
                let query = g.characteristic_query();
                for &card in &green {
                    assert_eq!(query.stats(card).power, 2 + providers);
                }
                assert_eq!(query.stats(blue).power, 4);
            })
            .expect("one indexed characteristic query");
        }
    }
}
