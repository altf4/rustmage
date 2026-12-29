// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    enters: Counters {
        minus_one: 1,
        plus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((None, 1)),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
        },
        &[Instruction::ScheduleTurnTrigger {
            event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayerOrPlaneswalker,
            ability: 0,
            once: false,
        }],
    )],
    ..CardRules::EMPTY
};
