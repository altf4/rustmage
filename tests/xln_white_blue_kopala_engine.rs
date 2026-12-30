use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const CREATURE: TargetSpec = TargetSpec::one(TargetRule::CREATURE);
const GROUPS: TargetPlan = TargetPlan::Groups(&[CREATURE, CREATURE]);
const DRAW: &[Instruction] = &[Instruction::draw(1)];
const SUBTYPE_TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentTargetSubtypeBundleTax {
            subtype: CreatureType::printed("Merfolk"),
            generic: 2,
        }],
    }],
    ..CardRules::EMPTY
};
const SPELL: CardRules = CardRules {
    effect: Effect::Spell(GROUPS, DRAW),
    ..CardRules::EMPTY
};
const ACTIVATOR: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            ..ActivationCost::ZERO
        },
        targets: GROUPS,
        program: DRAW,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const TRIGGER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: GROUPS,
        program: DRAW,
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn payment(activation: bool, generic: u32) -> Action {
    Action::PayCosts {
        payment: [0, 0, 0, u32::from(!activation), 0, generic],
    }
}

fn supply(game: &mut Game, player: Player, activation: bool, generic: u32) {
    game.clear_step_mana(false, false);
    let Action::PayCosts { payment } = payment(activation, generic) else {
        unreachable!()
    };
    game.state.players[player.index()].mana = payment;
}

fn announce(game: &mut Game, activation: bool, object: CardId) {
    let action = if activation {
        Action::AnnounceActivate {
            card: object,
            ability: 0,
            counter_payment: Counters::default(),
        }
    } else {
        Action::AnnounceCast { card: object }
    };
    act(game, action);
}

#[test]
fn target_bundle_tax_adds_once_per_opposing_provider_for_spells_and_activations() {
    let _scope = fixture_rules::activate(&[
        (card("Merfolk Looter"), &SUBTYPE_TAX),
        (card("Shock"), &SPELL),
        (card("Mind Stone"), &ACTIVATOR),
    ]);
    for player in [Player::P0, Player::P1] {
        for activation in [false, true] {
            for (providers, choice, surcharge) in
                [(0, 0, 0), (1, 1, 0), (1, 2, 2), (1, 0, 2), (2, 0, 4)]
            {
                let defender = player.other();
                let mut game = scenario(player);
                put(&mut game, player, "Merfolk Looter", Zone::Battlefield);
                for _ in 0..providers {
                    put(&mut game, defender, "Merfolk Looter", Zone::Battlefield);
                }
                let own_folk = put(&mut game, player, "Mist-Cloaked Herald", Zone::Battlefield);
                let first_folk = put(
                    &mut game,
                    defender,
                    "Mist-Cloaked Herald",
                    Zone::Battlefield,
                );
                let other_folk = put(&mut game, defender, "Briarberry Cohort", Zone::Battlefield);
                let cub = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
                let object = if activation {
                    put(&mut game, player, "Mind Stone", Zone::Battlefield)
                } else {
                    put(&mut game, player, "Shock", Zone::Hand)
                };
                let (first, second) = match choice {
                    0 => (first_folk, other_folk),
                    1 => (own_folk, cub),
                    _ => (cub, first_folk),
                };
                let generic = u32::from(activation) + surcharge;
                supply(&mut game, player, activation, generic);
                announce(&mut game, activation, object);
                act(&mut game, target(first));

                let saved = game.snapshot();
                let action = target(second);
                let index = game
                    .legal_actions()
                    .iter()
                    .position(|row| *row == action)
                    .unwrap();
                let mut indexed = game.clone();
                indexed.apply_index(player, game.revision(), index).unwrap();
                act(&mut game, action);
                assert_eq!(game.snapshot(), indexed.snapshot());
                indexed.restore(&saved).unwrap();
                act(&mut indexed, target(second));
                assert_eq!(game.snapshot(), indexed.snapshot());
                if game.legal_actions().contains(&Action::FinishTargets) {
                    act(&mut game, Action::FinishTargets);
                }
                assert_eq!(
                    game.observe(player).payment_request.unwrap().generic,
                    generic
                );
                act(&mut game, payment(activation, generic));
                settle(&mut game);
                assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
                assert_eq!(game.state.players[player.index()].mana, [0; 6]);
            }
        }
    }
}

#[test]
fn a_one_mana_short_target_is_rejected_with_the_untaxed_bundle_still_legal() {
    let _scope = fixture_rules::activate(&[
        (card("Merfolk Looter"), &SUBTYPE_TAX),
        (card("Shock"), &SPELL),
        (card("Mind Stone"), &ACTIVATOR),
    ]);
    let player = Player::P0;
    let defender = player.other();
    for activation in [false, true] {
        let mut game = scenario(player);
        let provider = put(&mut game, defender, "Merfolk Looter", Zone::Battlefield);
        let cub = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
        let second_cub = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
        let object = if activation {
            put(&mut game, player, "Mind Stone", Zone::Battlefield)
        } else {
            put(&mut game, player, "Shock", Zone::Hand)
        };
        let base = u32::from(activation);
        supply(&mut game, player, activation, base + 1);
        announce(&mut game, activation, object);
        act(&mut game, target(cub));
        assert!(!game.legal_actions().contains(&target(provider)));
        reject(&mut game, target(provider));
        act(&mut game, target(second_cub));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        act(&mut game, payment(activation, base));
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        assert_eq!(game.state.players[player.index()].mana[5], 1);
    }
}

#[test]
fn targeted_triggered_abilities_do_not_pay_the_bundle_tax() {
    let _scope = fixture_rules::activate(&[
        (card("Merfolk Looter"), &SUBTYPE_TAX),
        (card("Llanowar Elves"), &TRIGGER),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(
        &mut game,
        player.other(),
        "Merfolk Looter",
        Zone::Battlefield,
    );
    let second = put(
        &mut game,
        player.other(),
        "Mist-Cloaked Herald",
        Zone::Battlefield,
    );
    let creature = put(&mut game, player, "Llanowar Elves", Zone::Hand);
    game.clear_step_mana(false, false);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
    cast(&mut game, creature, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, target(first));
    act(&mut game, target(second));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn separate_subtype_and_kind_bundle_taxes_can_share_one_exact_target() {
    const MIXED_SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::OPPONENTS
                })),
                TargetSpec::one(TargetRule::Object(ObjectTarget {
                    kinds: 16,
                    nonland: true,
                    ..ObjectTarget::OPPONENTS
                })),
            ]),
            DRAW,
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (card("Merfolk Looter"), &SUBTYPE_TAX),
        (card("Shock"), &MIXED_SPELL),
    ]);
    let player = Player::P0;
    let opposing = player.other();
    let mut game = scenario(player);
    put(&mut game, opposing, "Merfolk Looter", Zone::Battlefield);
    let kasmina = put(
        &mut game,
        opposing,
        "Kasmina, Enigmatic Mentor",
        Zone::Battlefield,
    );
    game.add_counter(kasmina, CounterKind::Loyalty, 5);
    put(
        &mut game,
        opposing,
        "Callaphe, Beloved of the Sea",
        Zone::Battlefield,
    );
    put(&mut game, opposing, "Glorious Anthem", Zone::Battlefield);
    let mascot = put(&mut game, opposing, "Three Tree Mascot", Zone::Battlefield);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    supply(&mut game, player, false, 5);
    announce(&mut game, false, spell);
    act(&mut game, target(mascot));
    act(&mut game, target(mascot));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    assert_eq!(game.observe(player).payment_request.unwrap().generic, 5);
    act(&mut game, payment(false, 5));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn an_activated_ability_can_target_terror_without_considering_a_spell_only_life_tax() {
    let _scope = fixture_rules::activate(&[(card("Merfolk Looter"), &SUBTYPE_TAX)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    put(&mut game, defender, "Merfolk Looter", Zone::Battlefield);
    let merfolk = put(&mut game, defender, "Deeproot Elite", Zone::Battlefield);
    let terror = put(
        &mut game,
        defender,
        "Terror of the Peaks",
        Zone::Battlefield,
    );
    let enforcer = put(&mut game, player, "Law-Rune Enforcer", Zone::Battlefield);
    supply(&mut game, player, true, 1);
    announce(&mut game, true, enforcer);
    reject(&mut game, target(merfolk));
    act(&mut game, target(terror));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let life = game.state.players[player.index()].life;
    act(&mut game, payment(true, 1));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, life);
    assert!(game.object_view(terror).tapped);
    assert!(!game.object_view(merfolk).tapped);
}

#[test]
fn subtype_tax_recognizes_noncreature_kindred_and_uses_current_permanent_control() {
    const TREEFOLK_TAX: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentTargetSubtypeBundleTax {
                subtype: CreatureType::printed("Treefolk"),
                generic: 2,
            }],
        }],
        ..SUBTYPE_TAX
    };
    const NONLAND_SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::NONLAND_PERMANENT)),
            DRAW,
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (card("Merfolk Looter"), &TREEFOLK_TAX),
        (card("Shock"), &NONLAND_SPELL),
    ]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let provider = put(&mut game, defender, "Merfolk Looter", Zone::Battlefield);
    let host = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
    let kindred = put(&mut game, defender, "Lignify", Zone::Battlefield);
    game.state.objects[kindred as usize].attached_to = Some(game.object_ref(host));
    game.retimestamp_live_static_source(game.object_ref(kindred));
    assert!(!game.is_creature(kindred));
    assert!(game.has_subtype(kindred, "Treefolk"));
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let mut removed = game.clone();
    removed.move_object(provider, Zone::Graveyard);
    let mut transferred = game.clone();
    transferred.change_controller(transferred.object_ref(kindred), player);
    for (mut branch, generic) in [(game, 2), (removed, 0), (transferred, 0)] {
        supply(&mut branch, player, false, generic);
        announce(&mut branch, false, spell);
        act(&mut branch, target(kindred));
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(&mut branch, Action::FinishTargets);
        }
        assert_eq!(
            branch.observe(player).payment_request.unwrap().generic,
            generic
        );
        act(&mut branch, payment(false, generic));
        settle(&mut branch);
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            1
        );
    }
}
