// Official ruling requires animation after token entry; it is not a copiable exception.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::nontoken(ARTIFACT_KIND)),
        &[
            Instruction::may_pay_generic::<2>(1),
            Instruction::CopyEnteringPermanentThenAnimate(AnimationSpec {
                creature_types: AnimationCreatureTypes::Named(&["Robot", "Villain"]),
                base: Some((2, 2)),
                ..AnimationSpec::PERMANENT
            }),
        ],
    )],
    ..CardRules::EMPTY
};
