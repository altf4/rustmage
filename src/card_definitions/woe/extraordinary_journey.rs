// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
            program: &[
                Instruction::UpToTargets(AmountValue::ChosenX),
                Instruction::ExileTargetsPlayForOwnersWhileExiled,
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::NontokenCreaturesEnterFromExile),
            &[Instruction::draw(1)],
        ),
    ],
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
