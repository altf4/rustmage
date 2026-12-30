const SURGE: ManaCost = ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::NONLAND_PERMANENTS,
                BattlefieldGroupEffect::ReturnToHand,
            ),
            Instruction::IfPrintedManaAlternative {
                cost: SURGE,
                paid: true,
                skip: 1,
            },
            Instruction::create_tokens(Card(18395), 1),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Surge {
            mana: SURGE,
            x_symbols: 0,
        }],
    }],
    ..CardRules::EMPTY
};
