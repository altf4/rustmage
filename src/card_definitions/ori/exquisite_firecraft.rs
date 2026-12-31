// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::damage(4)]),
    extras: &CardExtras {
        uncounterable_stat_minimum: Some((
            StatValue::Count(CountFilter::in_your_graveyard(INSTANT_KIND | SORCERY_KIND)),
            2,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
