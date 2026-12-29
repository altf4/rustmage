// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::draw(2),
            Instruction::DiscardOneMatchingOr {
                filter: SearchFilter::AnyOf(&[
                    SearchFilter::Kinds(INSTANT_OR_SORCERY),
                    SearchFilter::AllOf(&[
                        SearchFilter::Creature,
                        SearchFilter::Keyword(Keywords::FLYING),
                    ]),
                ]),
                otherwise: 2,
            },
        ],
    }],
    ..CardRules::EMPTY
};
