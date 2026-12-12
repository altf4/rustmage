const THREE: ColorCount = ColorCount::Exactly(3);
const RESTRICTED: Mana = [2, 2, 2, 2, 2, 0];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(10),
            },
            Instruction::GrantExiledResultSpellColorCount(THREE),
            Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed(RESTRICTED),
                quality: &ManaQuality {
                    restriction: ManaRestriction::SpellColorCount(THREE),
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            }),
        ],
    ),
    ..CardRules::EMPTY
};
