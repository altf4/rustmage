pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CopyNextInstantSorcery { ability: 0 },
            Instruction::If {
                guard: StepGuard::Attacked,
                skip: 1,
            },
            Instruction::CopyNextInstantSorcery { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility::DELAYED_SPELL_COPY],
    ..CardRules::EMPTY
};
