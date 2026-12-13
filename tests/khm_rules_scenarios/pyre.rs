use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SACRIFICE_SEARCH: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            generic: 2,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: 1,
                    keywords: Keywords::NONE,
                    other: false,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchSacrificedCreatureTypeAndManaValue { increment: 1 }],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn sacrificial_search_uses_the_paid_creatures_exact_types_and_mana_value() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bow, &SACRIFICE_SEARCH)]);
    for sacrifice_changeling in [false, true] {
        let player = Player::P1;
        let mut game = scenario(player);
        let source = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let donor = put(
            &mut game,
            player,
            if sacrifice_changeling {
                "Three Tree Mascot"
            } else {
                "Grizzly Bears"
            },
            Zone::Battlefield,
        );
        let allowed = put(&mut game, player, "Taurean Mauler", Zone::Library);
        let wrong_type = put(&mut game, player, "Inspiring Overseer", Zone::Library);
        let wrong_value = put(&mut game, player, "Three Tree Mascot", Zone::Library);
        let wrong_kind = put(&mut game, player, "Phyrexian Arena", Zone::Library);
        let object = game.object_ref(donor);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        for _ in 0..8 {
            match game.state.pending {
                Pending::PayCosts { .. } => pay(&mut game),
                Pending::CastCosts { .. } => choose(&mut game, |action| {
                    matches!(action, Action::ChooseCastCost { .. })
                }),
                Pending::AdditionalCost { .. } => {
                    act(&mut game, Action::ChooseAdditionalCost { object })
                }
                Pending::Priority => break,
                _ => panic!("unexpected payment {:?}", game.state.pending),
            }
        }
        assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
        assert!(game.object_view(source).tapped);
        assert!(game.move_object(donor, Zone::Exile).moved);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(player));
        for card in [wrong_value, wrong_kind] {
            reject(&mut game, Action::ChooseSearch { card });
        }
        assert_eq!(
            game.legal_actions()
                .contains(&Action::ChooseSearch { card: wrong_type }),
            sacrifice_changeling
        );
        let mut decline = game.clone();
        act(&mut decline, Action::FinishSearch);
        assert_eq!(decline.object_view(allowed).zone, Zone::Library);
        let selected = if sacrifice_changeling {
            wrong_type
        } else {
            allowed
        };
        act(&mut game, Action::ChooseSearch { card: selected });
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.object_view(selected).zone, Zone::Battlefield);
    }
}
