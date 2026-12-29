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
            ActivationCost::mana_and_tap(generic(1)),
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)).with_self_sacrifice(),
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
