use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DAMAGE_AND_GROW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[
            Instruction::DamageRememberCreatures(3),
            Instruction::GrowRememberedDamagedCreatures {
                power: 5,
                toughness: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControlledDamageToSource;
const INTERCEPT: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REDIRECT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn provoked_creature_gets_five_power_only_after_actual_positive_damage() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &DAMAGE_AND_GROW),
        (Card::HillGiant, &INTERCEPT),
    ]);
    let player = Player::P0;
    let mut root = scenario(player);
    let spell = put(&mut root, player, "Shock", Zone::Hand);
    let recipient = put(
        &mut root,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    root.add_counter(recipient, CounterKind::PlusOne, 2);
    let mut direct = root.clone();
    cast(&mut direct, spell, Some(Target::Card(recipient)));
    settle(&mut direct);
    let object = direct.object_view(recipient);
    assert_eq!((object.power, object.damage), (9, 3));

    let mut prevented = root.clone();
    prevented.add_counter(recipient, CounterKind::Shield, 1);
    cast(&mut prevented, spell, Some(Target::Card(recipient)));
    settle(&mut prevented);
    let object = prevented.object_view(recipient);
    assert_eq!((object.power, object.damage), (4, 0));

    let protector = put(&mut root, player.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut root, spell, Some(Target::Player(player.other())));
    settle(&mut root);
    let object = root.object_view(protector);
    assert_eq!((object.power, object.damage), (8, 3));
    assert_eq!(root.object_view(recipient).power, 4);
    assert_eq!(
        root.observe(player).players[player.other().index()].life,
        20
    );
}
