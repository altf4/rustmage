pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RemoveAbilities {
                subject: Subject::Targets,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::SetCreatureForm {
                types: &["Snake"],
                colors: colors::GREEN,
                base: AmountValue::Fixed(1),
            },
            Instruction::draw(1),
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
