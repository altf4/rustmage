use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const EMBLEM: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: 8,
            },
            ordinal: None,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::Damage {
            amount: AmountValue::ManaSpent,
            mode: DamageMode::Normal,
        }],
    }],
    ..CardRules::EMPTY
};
const SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 3,
                colored: [0, 0, 0, 1, 0, 0],
            },
            x_symbols: 0,
            targets: TargetPlan::NONE,
            program: &[],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn a_cast_observer_deals_damage_equal_to_actual_mana_spent_on_the_cast_spell() {
    let emblem = Card::from_name("@emblem/neo-tezzeret").unwrap();
    let _rules = fixture_rules::activate(&[(emblem, &EMBLEM), (Card::Shock, &SPELL)]);
    let p = Player::P1;
    let mut base = scenario(p);
    base.create_emblem(p, emblem);
    let spell = put(&mut base, p, "Shock", Zone::Hand);
    for (action, expected) in [
        (Action::AnnounceCast { card: spell }, 1),
        (
            Action::AnnounceCleave {
                card: spell,
                face: CastFace::Normal,
                flash_surcharge: false,
                origin: PaidCastOrigin::Ordinary,
            },
            4,
        ),
    ] {
        let mut g = base.clone();
        act(&mut g, action);
        pay(&mut g);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 20 - expected);
    }
}
