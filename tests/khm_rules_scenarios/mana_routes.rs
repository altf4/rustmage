use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ROUTE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::DistinctColorPair { amount: 2 },
            quality: &ManaQuality {
                restriction: ManaRestriction::SpellKinds(1 | 32),
                retention: ManaRetention::Step,
                spell_bonus: ManaSpellBonus::None,
            },
        })],
    ),
    ..CardRules::EMPTY
};
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const CHOSEN_OR_LEGENDARY: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(GREEN),
            quality: &ManaQuality {
                restriction: ManaRestriction::ChosenTypeOrLegendaryCreatureSpell,
                retention: ManaRetention::Step,
                spell_bonus: ManaSpellBonus::None,
            },
        })],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn can_cast(game: &Game, card: CardId) -> bool {
    game.legal_actions().iter().any(|action| {
        matches!(action, Action::Cast { card: id, .. } | Action::AnnounceCast { card: id } if *id == card)
    })
}

#[test]
fn equal_color_pairs_have_ten_options_and_pay_only_for_creatures_and_enchantments() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &ROUTE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let instant = put(&mut game, player, "Opt", Zone::Hand);
    let creature = put(&mut game, player, "Llanowar Elves", Zone::Hand);
    let enchantment = put(&mut game, player, "Blighted Burgeoning", Zone::Hand);
    let artifact = put(&mut game, player, "Short Bow", Zone::Hand);
    put(&mut game, player.other(), "Forest", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let offered = game.legal_actions();
    let mut choices = 0;
    for action in &offered {
        let Action::ChooseMana { production } = action else {
            continue;
        };
        choices += 1;
        assert_eq!(production[5], 0);
        assert_eq!(production.iter().filter(|&&amount| amount == 2).count(), 2);
        assert_eq!(production.iter().sum::<u32>(), 4);
    }
    assert_eq!(choices, 10);
    reject(
        &mut game,
        Action::ChooseMana {
            production: [0, 1, 0, 0, 3, 0],
        },
    );
    let production = [0, 2, 0, 0, 2, 0];
    let action = Action::ChooseMana { production };
    let index = offered
        .iter()
        .position(|offered| *offered == action)
        .unwrap();
    let mut sibling = game.clone();
    sibling
        .apply_index(player, sibling.revision(), index)
        .unwrap();
    act(&mut game, action);
    assert_eq!(sibling.snapshot(), game.snapshot());
    assert_eq!(game.state.players[player.index()].mana, production);
    assert!(can_cast(&game, creature));
    assert!(can_cast(&game, enchantment));
    assert!(!can_cast(&game, instant));
    assert!(!can_cast(&game, artifact));
}

#[test]
fn the_chosen_type_or_legendary_mana_restriction_survives_removing_the_source() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bow, &CHOSEN_OR_LEGENDARY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let producer = put(&mut game, player, "Short Bow", Zone::Hand);
    let chosen = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let ordinary = put(&mut game, player, "Llanowar Elves", Zone::Hand);
    let legend = put(&mut game, player, "Titania, Voice of Gaea", Zone::Hand);
    let walker = put(&mut game, player, "Vivien on the Hunt", Zone::Hand);
    cast(&mut game, producer, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
        },
    );
    settle(&mut game);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 4];
    act(
        &mut game,
        Action::ActivateMana {
            card: producer,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: GREEN,
        },
    );
    assert!(game.move_object(producer, Zone::Graveyard).moved);
    assert!(can_cast(&game, chosen));
    assert!(!can_cast(&game, ordinary));
    game.state.players[player.index()].mana[4] += 1;
    assert!(can_cast(&game, legend));
    assert!(!can_cast(&game, walker));
}
