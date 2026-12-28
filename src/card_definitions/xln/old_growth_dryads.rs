// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPlayer {
                player: PlayerSet::Opponent,
                skip: 1,
            },
            Instruction::SearchFor {
                player: PlayerSet::Opponent,
                required: false,
                spec: SearchSpec {
                    filter: SearchFilter::BasicLand,
                    maximum: 1,
                    destination: SearchDestination::Battlefield,
                    tapped: true,
                    reveal: false,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
