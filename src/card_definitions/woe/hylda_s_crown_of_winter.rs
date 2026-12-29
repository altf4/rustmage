// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: StatValue::ControllerTurn,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(3))
            },
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::TappedCount(CountFilter::battlefield(
                    CastRelation::Opponent,
                    CREATURE_KIND,
                ))),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
