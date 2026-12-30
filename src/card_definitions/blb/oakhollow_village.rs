const fn subtype(name: &'static str) -> BattlefieldFilter {
    BattlefieldFilter {
        subtype: Some(name),
        ..BattlefieldFilter::YOURS
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Green, 1),
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpells),
        })]),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::GREEN),
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::Matching(&[
                    subtype("Frog"),
                    subtype("Rabbit"),
                    subtype("Raccoon"),
                    subtype("Squirrel"),
                ]),
                predicates: &[TargetPredicate::EnteredBattlefieldThisTurn],
                effect: BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                    remember: false,
                },
            }],
        ),
    ],
    ..CardRules::EMPTY
};
