// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::WithoutSubtype("Dragon")],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(3),
                    players: GroupDamagePlayers::None,
                    target_amount: 0,
                    exile_if_dies: None,
                },
            },
            Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Combination {
                    mask: colors::ALL,
                    amount: 4,
                },
                quality: &ManaQuality::restricted(ManaRestriction::SpellSubtype("Dragon")),
            }),
        ],
    ),
    ..CardRules::EMPTY
};
