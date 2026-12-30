// An exact source entry and a general artifact entry each qualify independently.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Sum(&[
                StatValue::SourceEnteredUnderYourControlThisTurn,
                StatValue::ArtifactEnteredThisTurn,
            ]),
            1,
        ),
        ..ActivatedAbility::tap(&[Instruction::create_tokens(Card::from_catalogue_id(5574), 1)])
    }],
    ..CardRules::EMPTY
};
