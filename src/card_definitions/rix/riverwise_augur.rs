// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::HandToTop,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: 2,
                optional_skip: None,
            },
        ],
    }],
    ..CardRules::EMPTY
};
