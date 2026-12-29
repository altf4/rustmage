// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
        &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::AnimateEntryResultIfSubtype {
                subtype: "Vehicle",
                spec: AnimationSpec::artifact(AnimationDuration::Permanent),
            },
        ],
    ),
    ..CardRules::EMPTY
};
