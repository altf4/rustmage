use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GIANT: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        predicate: &TargetPredicate::Subtype("Giant"),
    })),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: 0,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Giant"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 32,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::ReturnToBattlefield],
    ),
    ..CardRules::EMPTY
};

#[test]
fn returning_a_subtype_only_aura_requires_a_live_controlled_giant() {
    let aura_definition = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura_definition, &GIANT), (Card::Divination, &RETURN)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let aura = spawn(&mut game, p, aura_definition, Zone::Graveyard);
    let own_bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let foreign_giant = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);

    let mut no_match = game.clone();
    cast(&mut no_match, spell, Some(Target::Card(aura)));
    settle(&mut no_match);
    assert_eq!(no_match.object_view(aura).zone, Zone::Graveyard);

    let own_giant = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let exact = game.object_ref(own_giant);
    let mut kindred = CopyRecipe::new(Card::HillGiant);
    kindred.overrides = Some(CopyOverrides {
        kinds: Some(16 | 128),
        ..CopyOverrides::NONE
    });
    game.apply_temporary_copy(exact, kindred, CopyDeadline::EndOfTurn);
    assert!(!game.object_view(own_giant).is_creature());
    assert!(game.object_view(own_giant).has_subtype("Giant"));

    cast(&mut game, spell, Some(Target::Card(aura)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for wrong in [own_bear, foreign_giant] {
        let object = game.object_ref(wrong);
        reject(&mut game, Action::ChooseAuraAttachment { object });
    }
    act(&mut game, Action::ChooseAuraAttachment { object: exact });
    settle(&mut game);
    assert_eq!(game.object_view(aura).attached_to, Some(exact));

    let mut stolen = game.clone();
    stolen.change_controller(exact, p.other());
    stolen.state_based_actions();
    assert_eq!(stolen.object_view(aura).zone, Zone::Graveyard);

    let bear = game.copiable_recipe(game.object_ref(own_bear));
    game.apply_temporary_copy(exact, bear, CopyDeadline::EndOfTurn);
    game.state_based_actions();
    assert!(game.on_battlefield(own_giant));
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
}
