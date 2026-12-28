pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "When you cast your next instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.",
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyNextInstantSorcery { ability: 0 }],
        },
        SpellMode {
            text: "Target creature you control gains double strike until end of turn.",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DOUBLE_STRIKE,
            }],
        },
    ]),
    triggers: &[TriggeredAbility::DELAYED_SPELL_COPY],
    ..CardRules::EMPTY
};
