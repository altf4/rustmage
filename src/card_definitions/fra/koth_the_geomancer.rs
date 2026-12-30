// Direct Oracle and pinned XMage behavior; gated pending rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[
            Instruction::damage_players(PlayerSet::Opponent, 1),
            Instruction::IfEventObjectSubtype {
                subtype: "Mountain",
                skip: 1,
            },
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 1)),
        ],
    )],
    ..CardRules::EMPTY
};
