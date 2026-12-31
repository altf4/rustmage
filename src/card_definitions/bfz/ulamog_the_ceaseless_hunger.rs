pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    keywords: Keywords::INDESTRUCTIBLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfCast,
            targets: TargetPlan::exactly(2, TargetRule::Object(ObjectTarget::ANY)),
            program: &[Instruction::EXILE],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksDefendingPlayer,
            &[Instruction::ExileTopLibrary {
                players: PlayerSet::EventPlayer,
                amount: AmountValue::Fixed(20),
                result: LibraryExile::Only,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
