pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create two 3/3 colorless Golem artifact creature tokens.",
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5273), 2)],
        },
        SpellMode {
            text: "Each other artifact you control becomes a copy of target artifact you control until end of turn.",
            targets: one(TargetRule::your_permanent(ARTIFACT_KIND)),
            program: &[Instruction::CopyTargetToOtherControlledArtifactsUntilEndOfTurn],
        },
    ]),
    ..CardRules::EMPTY
};
