// Official ruling requires animation after token entry; it is not a copiable exception.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::nontoken(ARTIFACT_KIND)),
        &[
            Instruction::MayPayMana {
                cost: generic(2),
                skip: 1,
            },
            Instruction::CopyEnteringPermanentThenAnimate(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Robot", "Villain"]),
                base: Some((2, 2)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            }),
        ],
    )],
    ..CardRules::EMPTY
};
