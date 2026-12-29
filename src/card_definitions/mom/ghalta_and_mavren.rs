pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(12, 12),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YouAttack,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Make an attacking Dinosaur",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateSizedAttackingToken {
                    token: Card::from_catalogue_id(6070),
                    size: ResolvedStatValue::GreatestOtherAttackingCreaturePower,
                }],
            },
            SpellMode {
                text: "Make lifelink Vampires",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5575),
                    amount: AmountValue::Stat(StatValue::OtherAttackingCreatureCount),
                    tapped: false,
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
