// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
        &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::AnimateEntryResultIfSubtype {
                subtype: "Vehicle",
                spec: AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
