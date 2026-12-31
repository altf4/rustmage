const fn pilgrimage(maximum: u64) -> Instruction {
    Instruction::search(SearchSpec {
        filter: SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Forest")]),
        maximum,
        destination: SearchDestination::BattlefieldThenHand { battlefield: 1 },
        tapped: true,
        reveal: true,
    })
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter::in_your_graveyard(INSTANT_KIND | SORCERY_KIND)),
                    2,
                ),
                skip: 2,
            },
            pilgrimage(3),
            Instruction::Skip(1),
            pilgrimage(2),
        ],
    ),
    ..CardRules::EMPTY
};
