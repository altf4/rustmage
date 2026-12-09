use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const EMBLEM: Card = Card::from_catalogue_id(5338);
const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Artifact,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: true,
                }],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(0, REDUCTION)],
        },
    ],
    extras: &CardExtras {
        cost_reductions: &[REDUCTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn each_command_zone_emblem_pumps_its_artifact_creatures_and_discounts_its_artifact_spells() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &RULES)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let own = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let enemy = put(&mut game, other, "Gingerbrute", Zone::Battlefield);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for number in 0..=2 {
        if number != 0 {
            game.create_emblem(player, EMBLEM);
        }
        let mut branch = game.clone();
        assert_eq!(stats(&branch, own), (1 + number, 1 + number));
        assert_eq!(stats(&branch, enemy), (1, 1));
        assert_eq!(stats(&branch, bear), (2, 2));
        branch.state.players[player.index()].mana = [0, 0, 0, 0, 0, (2 - number) as u32];
        let artifact = put(&mut branch, player, "Goldvein Pick", Zone::Hand);
        cast(&mut branch, artifact, None);
        assert_eq!(
            branch.state.stack[0].cast.unwrap().mana_spent(),
            (2 - number) as u64
        );
    }
}
