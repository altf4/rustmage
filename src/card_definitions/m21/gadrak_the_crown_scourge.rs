const ATTACK_RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: false,
    unless: Some(StepGuard::at_least(
        StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
        4,
    )),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(ATTACK_RESTRICTION)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5302),
            amount: AmountValue::Stat(StatValue::NontokenCreaturesDiedThisTurn),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
