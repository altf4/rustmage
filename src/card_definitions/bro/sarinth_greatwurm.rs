pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersAny(EntryPredicate::Kinds(2)),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensFor {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(6972),
            amount: 1,
            tapped: true,
        }],
    }],
    ..CardRules::EMPTY
};
