pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ColorCount(ColorCount::Exactly(2)),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionSpec {
            look: 6,
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::ColorCount(ColorCount::Exactly(2)),
            optional: true,
            reveal: true,
            remainder: LibraryRemainder::BottomRandom,
        })],
    }],
    ..CardRules::EMPTY
};
