// Search is optional, bounded at two, and restricted to the printed type/MV union.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::KindsManaValue {
                    kinds: 49,
                    minimum: 0,
                    maximum: 1,
                },
                2,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
