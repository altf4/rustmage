use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};
const WATCH: CardRules = CardRules {
    effect: Effect::Creature(3, 8),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSpellDealsDamage,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageBattlefield {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            players: None,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const MASK: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayControllerLifeScaled {
                amount: AmountValue::DeathEventPower,
                skip: 1,
            },
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::DeathEventPower),
        ],
    }],
    ..CardRules::EMPTY
};
#[test]
fn spell_damage_counts_once_per_spell_and_batch_and_a_creature_dealing_damage_is_excluded() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCH), (Card::Shock, &SWEEP)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let watch = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    let original = g.state.stack.last().unwrap().clone();
    let copy = g.allocate_spell_copy(&original, p);
    g.state.stack.push(copy);
    settle(&mut g);
    assert_eq!(
        (g.object_view(watch).damage, g.object_view(foe).damage),
        (2, 2)
    );
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (22, 20)
    );
    let bite = put(&mut g, p, "Bite Down", Zone::Hand);
    announce(&mut g, bite, &[Target::Card(watch), Target::Card(foe)]);
    settle(&mut g);
    assert_eq!(g.object_view(foe).damage, 5);
    assert_eq!(g.state.players[p.index()].life, 22);
}
#[test]
fn bearer_power_is_the_exact_optional_life_payment_and_draw_quantity_after_death() {
    let aura = Card::from_name("Witness Protection").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &MASK)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let creature = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let mask = spawn(&mut g, p, aura, Zone::Hand);
    cast(&mut g, mask, Some(Target::Card(creature)));
    settle(&mut g);
    let growth = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, growth, Some(Target::Card(creature)));
    settle(&mut g);
    assert_eq!(stats(&g, creature).0, 6);
    g.move_object(creature, Zone::Graveyard);
    g.give_priority();
    g.prepare_triggers();
    let mut poor = g.clone();
    poor.state.players[p.index()].life = 5;
    settle(&mut poor);
    assert_eq!(poor.hand_count(p), 0);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let saved = g.snapshot();
    act(&mut g, Action::DeclineResolutionLife);
    settle(&mut g);
    assert_eq!((g.state.players[p.index()].life, g.hand_count(p)), (20, 0));
    g.restore(&saved).unwrap();
    act(&mut g, Action::PayResolutionLife);
    settle(&mut g);
    assert_eq!((g.state.players[p.index()].life, g.hand_count(p)), (14, 6));
}
