// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::sacrifice(
                PlayerSet::Targeted,
                SacrificeFilter::CREATURE,
                1,
            )],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::subtypes(&["Cartouche"])),
            &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        ),
    ],
    ..CardRules::EMPTY
};
