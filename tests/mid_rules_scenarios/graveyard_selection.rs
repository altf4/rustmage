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

const EXILE_AND_CHECK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileCardFromAnyGraveyardRemember,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    other: false,
                    source_only: false,
                    nonland: false,
                    keywords: Keywords::NONE,
                    subtype: None,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: Some(0),
            },
            Instruction::IfRememberedExileCardKind { kinds: 1, skip: 1 },
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
const PROHIBIT_EXILE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
    }],
    ..CardRules::EMPTY
};

#[test]
fn optional_graveyard_exile_supersedes_an_earlier_receipt_only_with_real_selected_cards() {
    let _r = fixture_rules::activate(&[
        (Card::Shock, &EXILE_AND_CHECK),
        (Card::HillGiant, &PROHIBIT_EXILE),
    ]);
    let p = Player::P0;
    let mut base = scenario(p);
    let library_creature = put(&mut base, p, "Bear Cub", Zone::Library);
    let opponent_creature = put(&mut base, p.other(), "Bear Cub", Zone::Graveyard);
    let land = put(&mut base, p, "Forest", Zone::Graveyard);
    for (choice, prohibited) in [
        (Some(opponent_creature), false),
        (Some(land), false),
        (None, false),
        (None, true),
    ] {
        let mut g = base.clone();
        if prohibited {
            put(&mut g, p, "Hill Giant", Zone::Battlefield);
        }
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        if let Some(id) = choice {
            let object = g.object_ref(id);
            act(&mut g, Action::SelectResolutionExile { object });
        } else if g
            .legal_actions()
            .contains(&Action::ChooseOptional { accept: false })
        {
            act(&mut g, Action::ChooseOptional { accept: false });
        }
        settle(&mut g);
        assert_eq!(g.object_view(library_creature).zone, Zone::Exile);
        assert_eq!(
            g.object_view(opponent_creature).zone,
            if choice == Some(opponent_creature) {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(
            g.object_view(land).zone,
            if choice == Some(land) {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(
            g.state.players[p.index()].life,
            if choice == Some(opponent_creature) {
                21
            } else {
                20
            }
        );
    }
}
