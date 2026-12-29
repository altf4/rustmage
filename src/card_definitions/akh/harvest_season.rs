// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchScaled {
            spec: SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: true,
                reveal: true,
            },
            maximum: AmountValue::Stat(StatValue::CONTROLLER_TAPPED_CREATURES),
        }],
    ),
    ..CardRules::EMPTY
};
