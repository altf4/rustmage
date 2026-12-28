const COMBAT_KEYWORDS: Keywords = Keywords::FLYING.union(Keywords::TRAMPLE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: COMBAT_KEYWORDS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::DestroyNonbasicLandsForEachPlayer,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::LAND,
            amount: AmountValue::Fixed(0),
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
