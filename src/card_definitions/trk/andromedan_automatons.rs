// Pinned Oracle and complete XMage class: any number of exact names can be found.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Name("Andromedan Automatons"),
                u64::MAX,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
