// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    keywords: Keywords::NONE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::BlightCost(2),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(2),
            },
            Instruction::draw(1),
            Instruction::lose_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
