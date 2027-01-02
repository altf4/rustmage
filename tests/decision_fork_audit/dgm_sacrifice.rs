use super::*;

const TYPES: u16 = ARTIFACT_KIND | CREATURE_KIND | ENCHANTMENT_KIND | LAND_KIND | PLANESWALKER_KIND;
const RENOUNCE: CardRules = spell(&[Instruction::sacrifice_multicolored(PlayerSet::Each, 1)]);
const RELEASE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::PERMANENT)),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::sacrifice_distinct_types(PlayerSet::Each, TYPES),
        ],
    ),
    ..CardRules::EMPTY
};
const CREATURE: CardRules = opener(2, 2);

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["Opt", "Slippery Bogle"])
            .other(&["Tithe Drinker"])
            .rules("Opt", &RENOUNCE)
            .rules("Slippery Bogle", &CREATURE)
            .rules("Tithe Drinker", &CREATURE)
            .start(audit);
        let first = t.game().object_ref(t.id("Slippery Bogle"));
        let second = t.game().object_ref(t.id("Tithe Drinker"));
        t.resolve("Opt");
        assert_eq!(t.kind(), K::EffectChoice);
        t.reject(Action::Sacrifice { object: second });
        t.act(Action::Sacrifice { object: first });
        assert_eq!(t.game().actor(), Some(P1));
        assert_eq!(
            t.game().observe(P1).effect_choice.unwrap().selected[P0.index()],
            [first]
        );
        t.act(Action::Sacrifice { object: second });
        assert_eq!(t.kind(), K::Priority);
        for id in [first.card, second.card] {
            assert_eq!(t.game().object_view(id).zone, Zone::Graveyard);
        }
    }
    {
        let mut t = Deal::new(&["Opt", "Ornithopter", "Bear Cub"])
            .other(&["Grizzly Bears", "Hill Giant"])
            .rules("Opt", &RELEASE)
            .rules("Ornithopter", &CREATURE)
            .rules("Bear Cub", &CREATURE)
            .rules("Grizzly Bears", &CREATURE)
            .rules("Hill Giant", &CREATURE)
            .start(audit);
        let [stolen, artifact, ordinary, enchantment, other] = [
            "Grizzly Bears",
            "Ornithopter",
            "Bear Cub",
            STARTER,
            "Hill Giant",
        ]
        .map(|name| t.game().object_ref(t.id(name)));
        t.cast("Opt", Some(Target::Card(stolen.card)));
        t.pass();
        assert_eq!(t.kind(), K::EffectChoice);
        assert_eq!(t.game().observe(P0).effect_choice.unwrap().required, [3, 1]);
        t.act(Action::Sacrifice { object: artifact });
        t.act(Action::Sacrifice { object: stolen });
        t.reject(Action::Sacrifice { object: ordinary });
        t.act(Action::Sacrifice {
            object: enchantment,
        });
        assert_eq!(t.game().actor(), Some(P1));
        assert!(t.game().on_battlefield(stolen.card));
        assert_eq!(
            t.game().observe(P1).effect_choice.unwrap().selected[P0.index()],
            [artifact, stolen, enchantment]
        );
        t.act(Action::Sacrifice { object: other });
        assert_eq!(t.kind(), K::Priority);
        assert!(t.game().on_battlefield(ordinary.card));
        for object in [stolen, artifact, enchantment, other] {
            assert_eq!(t.game().object_view(object.card).zone, Zone::Graveyard);
        }
    }
}
