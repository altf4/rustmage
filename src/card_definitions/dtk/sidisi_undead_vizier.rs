pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::EXPLOIT,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfExploits,
            &[
                Instruction::may(1),
                Instruction::search_required(SearchSpec {
                    filter: SearchFilter::Any,
                    maximum: 1,
                    destination: SearchDestination::Hand,
                    tapped: false,
                    reveal: false,
                }),
            ],
        ),
    ],

    ..CardRules::EMPTY
};
