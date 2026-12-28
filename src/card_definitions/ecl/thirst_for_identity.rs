// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Discard,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::Skip(1),
            Instruction::Discard(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
