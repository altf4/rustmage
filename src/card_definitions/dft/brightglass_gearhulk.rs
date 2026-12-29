// Search is optional, bounded at two, and restricted to the printed type/MV union.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::KindsManaValue {
                    kinds: CREATURE_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND,
                    minimum: 0,
                    maximum: 1,
                },
                2,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
