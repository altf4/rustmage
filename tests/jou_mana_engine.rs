//! Global and attached land mana triggers, and replacement of expiring mana.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GLOBAL: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LandTapManaBonus(1)],
    }],
    ..CardRules::EMPTY
};

#[track_caller]
fn branch(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let before = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    act(game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
}

#[test]
fn opposing_bonus_funds_nonbasic_land_and_uses_actual_types_after_sacrifice() {
    const LAND: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[
            ActivatedAbility::TAP_GREEN,
            ActivatedAbility::untargeted(
                ActivationCost::TAP.with_self_sacrifice(),
                &[Instruction::AddMana(ManaProduction::Fixed([
                    0, 1, 0, 0, 0, 1,
                ]))],
            ),
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Evolving Wilds").unwrap(), &LAND),
        (Card::from_name("Short Bow").unwrap(), &GLOBAL),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let land = put(&mut g, p, "Evolving Wilds", Zone::Battlefield);
        let spell = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        reject(&mut g, Action::AnnounceCast { card: spell });
        put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
        let mut paying = g.clone();
        branch(&mut paying, Action::AnnounceCast { card: spell });
        branch(
            &mut paying,
            Action::ActivateMana {
                card: land,
                ability: 0,
                payment: [0; 6],
                production: [0, 0, 0, 0, 1, 0],
                counter_payment: Counters::default(),
            },
        );
        pay(&mut paying);
        settle(&mut paying);
        assert!(paying.on_battlefield(spell));
        assert_eq!(paying.state.players[p.index()].mana, [0; 6]);

        branch(
            &mut g,
            Action::ActivateMana {
                card: land,
                ability: 1,
                payment: [0; 6],
                production: [0, 1, 0, 0, 0, 1],
                counter_payment: Counters::default(),
            },
        );
        assert_eq!(g.state.objects[land as usize].zone, Zone::Graveyard);
        assert_eq!(g.actor(), Some(p));
        reject(
            &mut g,
            Action::ChooseMana {
                production: [0, 0, 0, 0, 1, 0],
            },
        );
        for production in [[0, 1, 0, 0, 0, 0], [0, 0, 0, 0, 0, 1]] {
            let mut choice = g.clone();
            branch(&mut choice, Action::ChooseMana { production });
            assert_eq!(
                choice.state.players[p.index()].mana,
                [0, 1 + production[1], 0, 0, 0, 1 + production[5]]
            );
            assert_eq!(choice.state.players[p.other().index()].mana, [8; 6]);
        }
    }
}

#[test]
fn attached_combination_goes_to_land_controller_and_does_not_feed_global_trigger() {
    const AURA: CardRules = CardRules {
        effect: Effect::Aura(one(TargetRule::LAND)),
        aura: Some(AuraSpec::LAND),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachmentManaBonus(
                ManaProduction::Combination {
                    mask: colors::ALL,
                    amount: 2,
                },
            )],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Pacifism").unwrap(), &AURA),
        (Card::from_name("Short Bow").unwrap(), &GLOBAL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let aura = put(&mut g, p.other(), "Pacifism", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(land));
    put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    branch(&mut g, Action::TapMana { card: land });
    assert_eq!(g.actor(), Some(p));
    assert_eq!(g.observe(p).mana_tap_bonus_source, Some(g.object_ref(aura)));
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 0, 2],
        },
    );
    assert_eq!(
        g.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::ChooseMana { .. }))
            .count(),
        15
    );
    for first in 0..5 {
        for second in first..5 {
            let mut production = [0; 6];
            production[first] += 1;
            production[second] += 1;
            let mut choice = g.clone();
            branch(&mut choice, Action::ChooseMana { production });
            production[4] += 2;
            assert_eq!(choice.state.players[p.index()].mana, production);
            assert_eq!(choice.state.players[p.other().index()].mana, [8; 6]);
            assert_eq!(choice.state.pending, Pending::Priority);
        }
    }
}

const CONVERSION: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ExpiringManaBecomesColorless],
    }],
    ..CardRules::EMPTY
};

#[test]
fn colorless_conversion_preserves_riders_and_only_changes_expiring_mana() {
    use mana_lots::{ManaRestrictionView, ManaSpellBonusView, Quality};

    let provider = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &CONVERSION)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let id = spawn(&mut g, p, provider, Zone::Battlefield);
    let source = g.object_ref(id);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 2];
    let restricted = [2, 0, 0, 0, 0, 0];
    g.add_mana(p, restricted);
    let quality = Quality {
        restriction: ManaRestrictionView::CreatureSpells,
        spell_bonus: ManaSpellBonusView::Uncounterable,
        producer: Some(source),
        ..Quality::ORDINARY
    };
    g.add_produced_mana_lot(p, restricted, quality);
    g.add_combat_red(p, 1);
    g.clear_step_mana(true, true);
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 1, 0, 5]);
    assert_eq!(g.state.players[1].mana, [0; 6]);
    g.clear_step_mana(false, false);
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 0, 6]);
    assert_eq!(
        g.available_mana(p, mana_lots::Purpose::Other),
        [0, 0, 0, 0, 0, 4]
    );
    let lots = &g.state.mana_lots.as_ref().unwrap().pools[0];
    assert_eq!(lots.len(), 1);
    assert_eq!(lots[0].quality, quality);
    assert_eq!(lots[0].amounts, [0, 0, 0, 0, 0, 2]);
    g.move_object(id, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana[5], 6);
    g.clear_step_mana(false, true);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn competing_expiry_replacements_offer_colorless_in_apnap_order() {
    const OTHER: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::ExpiringManaBecomesBlack,
                StaticAbilityFragment::ExpiringManaBecomesRed,
            ],
        }],
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Short Bow").unwrap();
    let other = Card::from_name("Swiftfoot Boots").unwrap();
    let _rules = fixture_rules::activate(&[(card, &CONVERSION), (other, &OTHER)]);
    let mut g = scenario(Player::P1);
    g.state.step = Step::BeginCombat;
    for p in [Player::P0, Player::P1] {
        g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
        spawn(&mut g, p, card, Zone::Battlefield);
        spawn(&mut g, p, other, Zone::Battlefield);
    }
    let mut retained = g.clone();
    for p in [Player::P0, Player::P1] {
        retained.state.players[p.index()].mana = [0; 6];
        retained.add_combat_red(p, 1);
    }
    act(&mut retained, Action::Pass);
    act(&mut retained, Action::Pass);
    assert_eq!(retained.state.step, Step::Attackers);
    assert_eq!(retained.state.players[1].mana, [0, 0, 0, 1, 0, 0]);

    let colorless = Action::ChooseColorlessManaExpiryReplacement;
    let json = serde_json::to_value(&colorless).unwrap();
    assert_eq!(serde_json::from_value::<Action>(json).unwrap(), colorless);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.actor(), Some(Player::P1));
    reject(
        &mut g,
        Action::ChooseManaExpiryReplacement {
            color: ChoiceColor::Green,
        },
    );
    branch(&mut g, colorless);
    assert_eq!(g.actor(), Some(Player::P0));
    branch(
        &mut g,
        Action::ChooseManaExpiryReplacement {
            color: ChoiceColor::Black,
        },
    );
    assert_eq!(g.state.step, Step::Attackers);
    assert_eq!(g.state.players[0].mana, [0, 0, 2, 0, 0, 0]);
    assert_eq!(g.state.players[1].mana, [0, 0, 0, 0, 0, 2]);
    reject(&mut g, Action::ChooseColorlessManaExpiryReplacement);
}
