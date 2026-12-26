// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::EnsureArmy {
                player: PlayerSet::Controller,
                token: Card::from_catalogue_id(11159),
            },
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                subtype: &["Zombie"],
                remember: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
