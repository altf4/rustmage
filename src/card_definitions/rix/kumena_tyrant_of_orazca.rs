// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
const fn merfolk(amount: u32, other: bool) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::TapPermanents(amount),
        filter: SacrificeFilter {
            other,
            subtype: Some("Merfolk"),
            ..SacrificeFilter::ANY
        },
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(merfolk(1, true)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::cannot_be_blocked(Subject::Source)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(merfolk(3, false)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::draw(1)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(merfolk(5, false)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::ControlledPermanents(&[ControlledPermanentFilter {
                    subtype: Some("Merfolk"),
                    ..ControlledPermanentFilter::ANY
                }]),
                CounterKind::PlusOne,
                1,
            )],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
