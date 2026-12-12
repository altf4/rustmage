use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const CHOOSE_RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 2,
        }),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::GraveyardTargetForHand,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 1,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::CaptureEntryResult,
            Instruction::ReturnOtherGraveyardTargetsToBattlefield,
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: true,
            },
            Instruction::ScheduleEntryResultExile {
                own_end_step: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opponent_chooses_a_surviving_graveyard_target_and_only_the_other_gains_haste() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CHOOSE_RETURN)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    let a = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let b = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    announce(&mut g, spell, &[Target::Card(a), Target::Card(b)]);
    let checkpoint = g.snapshot();
    for lost in [false, true] {
        g.restore(&checkpoint).unwrap();
        if lost {
            g.move_object(a, Zone::Hand);
        }
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.actor(), Some(p.other()));
        let select = |g: &Game, id| Action::SelectGraveyardReturn {
            object: g.object_ref(id),
        };
        let wrong = select(&g, foreign);
        reject(&mut g, wrong);
        let picked = select(&g, b);
        act(&mut g, picked);
        settle(&mut g);
        assert_eq!(g.object_view(b).zone, Zone::Hand);
        if lost {
            assert!(!g.on_battlefield(a));
        } else {
            assert!(g.on_battlefield(a));
            assert!(g.keywords(a).contains(Keywords::HASTE));
            let mut blink = g.clone();
            blink.move_object(a, Zone::Exile);
            blink.move_object(a, Zone::Battlefield);
            for branch in [&mut g, &mut blink] {
                branch.begin_step(Step::End);
                branch.prepare_triggers();
                settle(branch);
            }
            assert_eq!(g.object_view(a).zone, Zone::Exile);
            assert!(blink.on_battlefield(a));
            assert!(!blink.keywords(a).contains(Keywords::HASTE));
        }
    }
}
