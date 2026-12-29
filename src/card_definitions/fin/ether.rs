pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::TAP
        },
        &[
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Blue, 1)),
            Instruction::CopyNextInstantSorcery { ability: 0 },
        ],
    )],
    triggers: &[TriggeredAbility::DELAYED_SPELL_COPY],
    ..CardRules::EMPTY
};
