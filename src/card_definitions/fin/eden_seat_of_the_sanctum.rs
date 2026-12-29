const YOUR_PERMANENT_CARD: TargetRule = TargetRule::in_your_graveyard(PERMANENT_KINDS);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(5))
            },
            &[
                Instruction::mill(PlayerSet::Controller, 2),
                Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
                Instruction::Reflexive { ability: 0 },
            ],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::Filtered {
            base: &YOUR_PERMANENT_CARD,
            predicate: &TargetPredicate::OtherThanPhysicalSource,
        }),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
