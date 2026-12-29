pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::other_enters_you(
            EntryPredicate::subtypes(&["Elf"]),
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5310), 1)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            mana_component: true,
            generic: 5,
            colored: [0, 0, 0, 0, 2, 0],
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_PERMANENTS,
            predicates: &[TargetPredicate::Subtype("Elf")],
            effect: BattlefieldGroupEffect::Modify {
                power: 2,
                toughness: 2,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::DEATHTOUCH,
            },
        }],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
