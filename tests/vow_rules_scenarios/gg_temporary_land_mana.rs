use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};
const GREEN: [u32; 6] = [0, 0, 0, 0, 3, 0];
const ENCHANTMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[Instruction::GrantTargetActivationUntilEndOfTurn(0)],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed(GREEN))],
    }],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const NO_TARGET: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    ..CardRules::EMPTY
};
#[test]
fn a_land_controller_can_fund_a_green_spell_from_an_opponents_resolved_hidden_activation_template()
{
    let p = Player::P0;
    let other = p.other();
    let charm = Card::from_name("Archdruid's Charm").unwrap();
    let enchant = Card::from_name("Roaring Earth").unwrap();
    let _r = fixture_rules::activate(&[(enchant, &ENCHANTMENT), (charm, &NO_TARGET)]);
    let mut g = scenario(p);
    let land = put(&mut g, other, "Mountain", Zone::Battlefield);
    let source = spawn(&mut g, p, enchant, Zone::Hand);
    cast(&mut g, source, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    settle(&mut g);
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let grant = g.observe(p).self_granted_abilities.unwrap()[0];
    let tap = Action::AnnounceSelfGrantedMana {
        source: g.object_ref(land),
        grant_timestamp: grant.timestamp,
        counter_payment: Counters::default(),
        production: GREEN,
    };
    g.move_object(source, Zone::Hand);
    let pay_for = spawn(&mut g, other, charm, Zone::Hand);
    g.state.players[other.index()].mana = [0; 6];
    act(&mut g, Action::Pass);
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert!(!expired.legal_actions().contains(&tap));
    act(&mut g, Action::AnnounceCast { card: pay_for });
    let i = g.legal_actions().iter().position(|a| a == &tap).unwrap();
    let saved = g.snapshot();
    let mut indexed = g.clone();
    indexed.apply_index(other, indexed.revision(), i).unwrap();
    act(&mut g, tap);
    assert_eq!(indexed.snapshot(), g.snapshot());
    if g.state.players[other.index()].mana != GREEN {
        pay(&mut g);
    }
    assert_eq!(g.state.players[other.index()].mana, GREEN);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(pay_for).zone, Zone::Graveyard);
    indexed.restore(&saved).unwrap();
    assert!(!indexed.object_view(land).tapped);
}
