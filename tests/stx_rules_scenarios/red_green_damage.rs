//! Cost characteristics survive independent spell copies. Excess assignment precedes prevention.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ALL_CREATURES: BattlefieldFilter = BattlefieldFilter {
    kinds: 1,
    relation: -1,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DamageBattlefieldExceptSubtypeScaled {
                filters: &[ALL_CREATURES],
                excluded_subtype: "Dragon",
                amount: AmountValue::ExiledCostManaValue,
            },
            Instruction::ExileDamagedIfDiesThisTurn,
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileGraveyardRememberManaValue,
            filter: SacrificeFilter {
                kinds: 4 | 8,
                source_only: false,
                other: false,
                tokens: None,
                nonland: false,
                keywords: Keywords::NONE,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const SPLIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::DamageTargetExcessToController(5)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn paid_spell_value_survives_copies_and_only_actual_damaged_non_dragons_receive_exile() {
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &SWEEP),
        (Card::from_name("Opt").unwrap(), &COPY),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let wrong = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut game, p.other(), "Murder", Zone::Graveyard);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());
    let paid = put(&mut game, p, "Murder", Zone::Graveyard);
    let twice = put(&mut game, p.other(), "Gigantosaurus", Zone::Battlefield);
    let protected = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.add_counter(protected, CounterKind::Shield, 1);
    let dragon = put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    act(&mut game, announce);
    for id in [wrong, foreign] {
        let object = game.object_ref(id);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    let object = game.object_ref(paid);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(paid).zone, Zone::Exile);
    // The exiled card's new incarnation cannot be the source of the stored value.
    game.move_object(paid, Zone::Hand);
    let checkpoint = game.snapshot();
    let mut single = game.clone();
    settle(&mut single);
    assert_eq!(single.object_view(twice).damage, 3);
    assert_eq!(single.object_view(protected).damage, 0);
    let destroy = put(&mut single, p, "Murder", Zone::Hand);
    cast(&mut single, destroy, Some(Target::Card(protected)));
    settle(&mut single);
    assert_eq!(single.object_view(protected).zone, Zone::Graveyard);
    let copier = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, copier, Some(Target::Spell(spell)));
    settle(&mut game);
    assert_eq!(game.object_view(protected).zone, Zone::Exile);
    assert_eq!(game.object_view(twice).damage, 6);
    assert_eq!(game.object_view(dragon).damage, 0);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    let destroy = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(twice)));
    settle(&mut game);
    assert_eq!(game.object_view(twice).zone, Zone::Exile);
    game.restore(&checkpoint).unwrap();
    assert_eq!(game.snapshot(), checkpoint);
}

#[test]
fn marked_damage_splits_at_lethal_and_shield_prevention_does_not_refund_the_split() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &SPLIT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[creature as usize].damage = 1;
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    let mut shield = game.clone();
    shield.add_counter(creature, CounterKind::Shield, 1);
    let life = game.state.players[p.other().index()].life;
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.other().index()].life, life - 3);
    settle(&mut shield);
    assert_eq!(shield.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(shield.object_view(creature).damage, 1);
    assert_eq!(shield.counter_count(creature, CounterKind::Shield), 0);
    assert_eq!(shield.state.players[p.other().index()].life, life - 3);
}
