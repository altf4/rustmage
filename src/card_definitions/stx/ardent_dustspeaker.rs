pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::MoveOwnedGraveyardCard {
                    kinds: 12,
                    to_bottom: true,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::ExileTopPlay {
                amount: 2,
                next_turn: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
