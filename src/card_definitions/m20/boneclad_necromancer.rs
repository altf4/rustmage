pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        program: &[
            Instruction::may(3),
            Instruction::ExileTargetsRemember,
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::Any,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5258), 1),
        ],
    }],
    ..CardRules::EMPTY
};
