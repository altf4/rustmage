// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 3,
        })),
        &[
            Instruction::Destroy,
            Instruction::If {
                guard: StepGuard::YourTurn,
                skip: 1,
            },
            Instruction::create_tokens(Card(5246), 1),
        ],
    ),
    ..CardRules::EMPTY
};
