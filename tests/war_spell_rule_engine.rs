use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const KASMINA: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellTargetBundleTax {
            kinds: 1 | PLANESWALKER_KIND,
            generic: 2,
        }],
    }],
    ..CardRules::EMPTY
};
const DOUBLE_TARGET: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | PLANESWALKER_KIND as u8,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 2,
            max: 2,
        }),
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn each_target_tax_provider_charges_once_for_the_entire_target_bundle() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &KASMINA), (Card::Shock, &DOUBLE_TARGET)]);
    for player in [Player::P0, Player::P1] {
        for providers in [0u32, 1, 2] {
            let mut game = scenario(player);
            let defender = player.other();
            for _ in 0..providers {
                spawn(&mut game, defender, provider, Zone::Battlefield);
            }
            spawn(&mut game, player, provider, Zone::Battlefield);
            let creature = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
            let walker = put(
                &mut game,
                defender,
                "Mu Yanling, Sky Dancer",
                Zone::Battlefield,
            );
            game.add_counter(walker, CounterKind::Loyalty, 5);
            let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
            let announce = Action::AnnounceCast { card: spell };
            game.state.players[player.index()].mana =
                [0, 0, 0, 1, 0, (2 * providers).saturating_sub(1)];
            if providers != 0 {
                reject(&mut game, announce.clone());
            }
            game.state.players[player.index()].mana[5] = 2 * providers;
            act(&mut game, announce);
            for card in [creature, walker] {
                act(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(card),
                    },
                );
            }
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            }
            pay(&mut game);
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].mana, [0; 6]);
            assert_eq!(game.state.players[player.index()].life, 21);
        }
    }
}

const DOMRI: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantSpellsCastUncounterableThisTurn { kinds: 1 }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn caster_owned_turn_grant_protects_only_its_matching_cast_spells() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DOMRI)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let grant = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, grant, None);
        settle(&mut game);
        for (name, destination) in [
            ("Bear Cub", Zone::Battlefield),
            ("Candy Trail", Zone::Graveyard),
        ] {
            let spell = put(&mut game, player, name, Zone::Hand);
            let answer = put(&mut game, player.other(), "Counterspell", Zone::Hand);
            cast(&mut game, spell, None);
            act(&mut game, Action::Pass);
            assert_eq!(game.actor(), Some(player.other()));
            cast(&mut game, answer, Some(Target::Spell(spell)));
            settle(&mut game);
            assert_eq!(game.object_view(spell).zone, destination);
        }
        game.state.step = Step::End;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.active, player.other());
        assert_eq!(game.player_cast_grants_view(player.index()), None);
    }
}

#[test]
fn target_bundle_cost_work_is_bounded_with_more_recipients_and_providers() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &KASMINA)]);
    let actor = Player::P0;
    for population in [40, 171] {
        for providers in [1u64, 8] {
            let mut game = scenario(actor);
            let sources: Vec<_> = (0..providers)
                .map(|_| spawn(&mut game, actor.other(), provider, Zone::Battlefield))
                .collect();
            let recipients: Vec<_> = (0..population)
                .map(|_| {
                    let id = put(&mut game, actor.other(), "Bear Cub", Zone::Battlefield);
                    BoundTarget {
                        group: 0,
                        target: Target::Card(id),
                        object: Some(game.object_ref(id)),
                    }
                })
                .collect();
            Game::limit_next_legality_check(100 * game.state.objects.len());
            assert_eq!(
                game.check_work(|| game.per_target_adjustments(actor, &recipients, None)),
                Some((2 * providers, 0))
            );
            for source in sources {
                game.move_object(source, Zone::Graveyard);
            }
            Game::limit_next_legality_check(100 * game.state.objects.len());
            assert_eq!(
                game.check_work(|| game.per_target_adjustments(actor, &recipients, None)),
                Some((0, 0))
            );
        }
    }
}
